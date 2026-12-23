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
"""Makes of each case of cases.json what the Python backend makes of it: its result file, its
memory and its job result's JSON, both as the job's row and as a response write it"""

import json
import sys
from pathlib import Path

import numpy as np
import xarray as xr
from h5_dump import describe

from libs.device_parameters import DeviceCalibration
from libs.quantum_executor.base.circuits import CircuitReadout
from libs.quantum_executor.base.quantum_job import read_job_from_hdf5, save_job_in_hdf5
from libs.quantum_executor.base.quantum_job.dtos import MeasLvl, MeasRet, QuantumJob
from services.scheduler.tasks import _get_job_result


def get_values(values):
    return np.array([complex(float(re), float(im)) for re, im in values], dtype=complex)


def get_dataset(channels, is_averaged):
    variables = {}
    for channel, values in enumerate(channels):
        values = get_values(values)
        dimension = f"acq_index_{channel}"
        if is_averaged:
            variables[channel] = xr.DataArray(
                values.mean(keepdims=True), dims=(dimension,)
            )
        else:
            variables[channel] = xr.DataArray(
                values.reshape(-1, 1), dims=("repetition", dimension)
            )
    return xr.Dataset(variables)


def main(folder: Path):
    cases = json.loads((folder / "cases.json").read_text())
    calibration = DeviceCalibration(
        name="d",
        version="0",
        qubits=[],
        discriminators={"lda": cases["discriminators"]},
        last_calibrated="2026-12-23T00:00:00Z",
    )
    for index, case in enumerate(cases["jobs"]):
        meas_return = MeasRet(case["meas_return"])
        job = QuantumJob(
            tuid=case["tuid"],
            job_id=case["job_id"],
            meas_return=meas_return,
            meas_level=MeasLvl(case["meas_level"]),
            meas_return_cols=case["meas_return_cols"],
            n_qubits=case["n_qubits"],
            shots=case["shots"],
            readouts=[CircuitReadout.from_dict(r) for r in case["readouts"]],
            raw_results={
                name: get_dataset(channels, meas_return == MeasRet.AVERAGED)
                for name, channels in case["results"]
            },
        )
        file = folder / f"py-{index}.hdf5"
        save_job_in_hdf5(job, file)
        result = _get_job_result(read_job_from_hdf5(file), calibration)
        (folder / f"py-{index}.model.json").write_text(result.model_dump_json())
        (folder / f"py-{index}.response.json").write_text(
            json.dumps(
                result.model_dump(mode="json"),
                separators=(",", ":"),
                ensure_ascii=False,
            )
        )
        (folder / f"py-{index}.dump.json").write_text(json.dumps(describe(file)))
        rust = folder / f"rs-{index}.hdf5"
        (folder / f"rs-{index}.dump.json").write_text(json.dumps(describe(rust)))
        # what the Python backend reads of the file the Rust one wrote
        result = _get_job_result(read_job_from_hdf5(rust), calibration)
        (folder / f"rs-{index}.read-by-py.json").write_text(result.model_dump_json())


if __name__ == "__main__":
    main(Path(sys.argv[1]))
