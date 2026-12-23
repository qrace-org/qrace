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
"""Times the Python rfqontrol executor on the twin, to compare with bcc-executor's
twin_perf example, from the repository's root:

    BCC_ENV_FILE=/nonexistent PYTHONPATH=. /usr/bin/time -l python dev/perf/twin_executor.py
"""

import shutil
import statistics
import tempfile
import time
from pathlib import Path

from libs.quantum_executor.base.circuits import QasmCircuit
from libs.quantum_executor.base.executor import create_experiment_folder
from libs.quantum_executor.base.quantum_job.dtos import NativeQobjConfig
from tests.utils.chips import BELL_STATE, get_chip_executor
from tests.utils.circuits import get_qasm
from tests.utils.fixtures import get_fixture_path

# the runs whose median is reported, after the first
RUNS = 7


def main(folder: Path):
    seed_file = folder / "seed.toml"
    shutil.copy(get_fixture_path("sim_2q.seed.toml"), seed_file)
    start = time.perf_counter()
    executor = get_chip_executor(folder, seed_file)
    print(f"start: {(time.perf_counter() - start) * 1e3:.1f} ms")

    measured = "c[0] = measure $0;\nc[1] = measure $1;"
    czs = "h $0;\nh $1;\n" + "cz $0, $1;\n" * 20
    native_config = NativeQobjConfig.from_measurement_settings(
        meas_level=1, meas_return="single", shots=1000, n_qubits=2
    )
    for name, body in [("bell", BELL_STATE), ("20 CZs", czs)]:
        qasm = get_qasm(f"{body}\n{measured}", num_clbits=2)
        circuit = QasmCircuit(name="test", qasm=qasm, num_clbits=2)

        def run():
            start = time.perf_counter()
            (experiment,) = executor.to_circuit_experiments([circuit], native_config)
            tuid, _ = create_experiment_folder(executor)
            executor.run_native(
                experiment,
                native_config=native_config,
                logger=executor.create_logger(tuid),
            )
            return (time.perf_counter() - start) * 1e3

        first = run()
        median = statistics.median(run() for _ in range(RUNS))
        print(f"{name}: first {first:.1f} ms, then a median of {median:.1f} ms")
    executor.close()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        main(Path(directory))
