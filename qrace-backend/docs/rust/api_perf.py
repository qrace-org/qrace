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
"""Measures the API alone, `python -m main serve` against `bcc serve`

It needs both backends and their comparison harness, so run it from a checkout of commit
5b8b69d, the last to hold them:

    git worktree add ../both 5b8b69d && cd ../both
    cargo build --release -p bcc && uv sync --dev
    uv run python <path to this file> target/release/bcc --runs 5

Each serves system_test and sim_1q with a mock MSS and no workers. Measured: the time until
/health answers, the resident memory idle, the medians of 200 GET /health and of 100 job
uploads to system_test, and the memory after them. Medians over the runs.
"""

import argparse
import json
import statistics
import sys
import tempfile
import time
import uuid
from pathlib import Path

sys.path.insert(0, str(Path.cwd()))

from tests.parity.corpus import ALICE, Client  # noqa: E402
from tests.parity.harness import FIXTURES, Backend  # noqa: E402
from tests.parity.lifecycle import _X  # noqa: E402
from tests.parity.perf import _memory_mb  # noqa: E402

PYTHON_API = [sys.executable, "-m", "main", "serve"]


def measure(command):
    with tempfile.TemporaryDirectory() as folder:
        backend = Backend(command, Path(folder))
        try:
            figures = {"start until /health answers (s)": backend.ready_after}
            time.sleep(3)
            figures["memory idle (MB)"] = _memory_mb(backend.process.pid)
            client = Client(backend)
            # published as a worker would, so that the API takes jobs for it
            info = (FIXTURES / "static_properties.json").read_text()
            calibration = json.loads((FIXTURES / "dynamic_properties.json").read_text())
            calibration["last_calibrated"] = "2030-01-01T00:00:00.000000Z"
            backend.query(
                "INSERT OR REPLACE INTO device_parameters VALUES (?, ?, ?)",
                ("system_test", json.dumps(json.loads(info)), json.dumps(calibration)),
            )
            health = []
            for _ in range(200):
                started = time.monotonic()
                client.call("health", "GET", "/health", should_record=False)
                health.append((time.monotonic() - started) * 1000)
            figures["GET /health p50 (ms)"] = statistics.median(health)
            uploads = []
            for _ in range(100):
                job_id = str(uuid.uuid4())
                token = client.token("t", ALICE, job_id)
                body = json.dumps(
                    {
                        "job_id": job_id,
                        "params": {"circuits": [_X], "shots": 1024, "meas_level": 2},
                    }
                )
                started = time.monotonic()
                response = client.upload("upload", body, token=token, path="/jobs")
                uploads.append((time.monotonic() - started) * 1000)
                assert response.status_code == 200, response.text
            figures["job upload p50 (ms)"] = statistics.median(uploads)
            figures["memory after the requests (MB)"] = _memory_mb(backend.process.pid)
            return figures
        finally:
            backend.process.terminate()
            backend.process.wait(timeout=30)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("bcc")
    parser.add_argument("--runs", type=int, default=5)
    args = parser.parse_args()
    commands = {
        "Python": PYTHON_API,
        "Rust": [str(Path(args.bcc).resolve()), "serve"],
    }
    results = {name: [] for name in commands}
    for _ in range(args.runs):
        for name, command in commands.items():
            results[name].append(measure(command))
    print("| Figure | Python | Rust |\n| --- | --- | --- |")
    for figure in results["Python"][0]:
        values = [
            statistics.median(run[figure] for run in results[name]) for name in commands
        ]
        print(f"| {figure} | {values[0]:.2f} | {values[1]:.2f} |")


main()
