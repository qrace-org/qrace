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
"""Times the Python backend's upload check and preprocessing of the jobs of
tests/perf.rs, and prints each one's median milliseconds a circuit as JSON

    python perf.py <jobs.json>
"""

import json
import statistics
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

# sets up the test environment and imports the backend
import differential as backend  # noqa: E402

from libs.quantum_executor.base.circuits import CircuitJobParams  # noqa: E402
from libs.quantum_executor.base.pulse_limits import (  # noqa: E402
    check_pulse_limits,
    get_calibrated_frame_frequencies,
)
from libs.quantum_executor.base.quantum_job.dtos import (  # noqa: E402
    NativeQobjConfig,
)


def main(jobs_file: Path) -> None:
    jobs = json.loads(jobs_file.read_text())
    executor = backend._get_executor(jobs_file.parent, jobs["device"])
    config = executor.backend_config
    results = {}
    for job in jobs["jobs"]:
        params = CircuitJobParams(circuits=job["circuits"], shots=1000)
        native = NativeQobjConfig.from_circuit_job_params(
            params, n_qubits=config.general_config.num_qubits
        )

        def upload():
            assert backend._upload(executor, params, True) is None

        def preprocess():
            check_pulse_limits(
                [backend.read_circuit(c, config).pulses for c in params.circuits],
                shots=params.shots,
                limits=config.pulse_limits,
                frame_frequencies=get_calibrated_frame_frequencies(config),
            )
            executor.to_circuit_experiments(params.circuits, native)

        count = len(params.circuits)
        results[job["name"]] = [_median(upload) / count, _median(preprocess) / count]
    print(json.dumps(results))


def _median(task) -> float:
    """The median milliseconds of the task's runs, after one to warm up"""
    task()
    times = []
    end = time.perf_counter() + 2.0
    while len(times) < 7 or (len(times) < 200 and time.perf_counter() < end):
        start = time.perf_counter()
        task()
        times.append(time.perf_counter() - start)
    return statistics.median(times) * 1e3


if __name__ == "__main__":
    main(Path(sys.argv[1]))
