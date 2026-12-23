# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""Runs the jobs of jobs.json on the Python backend's rfqontrol executor, on its twin, and
compares each with what the Rust executor made of it"""

import json
import pickle
import sys
from pathlib import Path

import h5py

from libs.device_parameters import BackendConfig, DeviceCalibration
from libs.quantum_executor.base.circuits import CircuitJobParams
from libs.quantum_executor.base.executor import preprocess_circuits, run_job
from libs.quantum_executor.base.quantum_job import read_job_from_hdf5
from libs.quantum_executor.rfqontrol.executor import RfqontrolExecutor
from services.scheduler.tasks import _get_job_result
from tests.utils.fixtures import get_fixture_path


def get_datasets(file: Path):
    """Gets each attribute, but the tuid, and each dataset of the file, by its path"""
    found = {}

    def visit(name, item):
        for key, value in item.attrs.items():
            found[f"{name}@{key}"] = str(value)
        if isinstance(item, h5py.Dataset):
            values = item[()]
            found[name] = (values.dtype.str, values.shape, values.tobytes())

    with h5py.File(file, "r") as handle:
        visit("", handle)
        handle.visititems(visit)
    del found["@tuid"]
    return found


def main(folder: Path):
    jobs = json.loads((folder / "jobs.json").read_text())
    seed_file = folder / "seed.toml"
    backend_config = BackendConfig.from_toml(
        folder / "backend_config.toml", seed_file=seed_file
    )
    executor = RfqontrolExecutor(
        hardware_config_file=get_fixture_path("dummy-hardware-config.json"),
        instruments_file=get_fixture_path("dummy-instruments.yml"),
        backend_config=backend_config,
        data_dir=folder / "python",
        calib_spi_conf=get_fixture_path("dummy_spi_config.calib.toml"),
        calib_seed_file=seed_file,
    )
    calibration = DeviceCalibration.from_config(backend_config)
    failures = []
    for index, job in enumerate(jobs):
        job_id = f"job-{index}"
        duration, _ = preprocess_circuits(
            executor, CircuitJobParams.model_validate(job), job_id, folder / "python"
        )
        file = Path(run_job(executor, job_id, folder / "python"))
        rust_duration = float((folder / f"{job_id}.duration").read_text())
        if duration != rust_duration:
            failures.append(f"{job_id}: duration {rust_duration}, not {duration}")
        rust_file = folder / f"{job_id}.hdf5"
        expected, found = get_datasets(file), get_datasets(rust_file)
        differing = sorted(
            key
            for key in expected.keys() | found.keys()
            if expected.get(key) != found.get(key)
        )
        if differing:
            failures.append(f"{job_id}: the files differ at {differing}")
        result = _get_job_result(read_job_from_hdf5(file), calibration)
        rust_result = (folder / f"{job_id}.json").read_text()
        if result.model_dump_json() != rust_result:
            failures.append(f"{job_id}: the job results differ")
        print(f"{job_id}: {duration} s, {len(result.memory)} circuits")
    executor.close()
    if failures:
        sys.exit("\n".join(failures))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
