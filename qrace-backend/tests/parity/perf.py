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
"""Measures `bcc start` against `python -m main start` on the dummy clusters and simulators

Run from the repository root, with the Rust binary built:

    cargo build --release -p bcc
    uv run python -m tests.parity.perf target/release/bcc

Each backend serves system_test and sim_1q with a mock MSS. Measured are the time until the
API answers and every worker is ready, the resident memory of its processes, the time from
a job's upload to its result, one job at a time, and the jobs a second of a queue uploaded
at once. The backends are measured in turn, `--runs` times each, and the medians reported.
"""

import argparse
import json
import os
import statistics
import subprocess
import sys
import tempfile
import time
import uuid
from pathlib import Path
from typing import Dict, List

from .corpus import ADMIN, ALICE, Client
from .harness import Backend
from .lifecycle import _OVERRIDES, _X, PYTHON_BACKEND

_DEVICES = {"system_test": "", "sim_1q": "/sim_1q"}
_LATENCY_JOBS = 30
_QUEUED_JOBS = 60


def _memory_mb(pid: int) -> float:
    """The resident memory of the process and its descendants"""
    rows = subprocess.check_output(["ps", "-axo", "pid=,ppid=,rss="], text=True)
    table = [tuple(map(int, row.split())) for row in rows.splitlines()]
    family = {pid}
    while True:
        more = {child for child, parent, _ in table if parent in family} - family
        if not more:
            break
        family |= more
    return sum(rss for child, _, rss in table if child in family) / 1024


class Run:
    def __init__(self, backend: Backend):
        self.backend = backend
        self.client = Client(backend)

    def wait_until_ready(self) -> float:
        log = self.backend.folder / "api.log"
        while log.read_text(errors="replace").count("worker is ready") < 3:
            if self.backend.process.poll() is not None:
                raise RuntimeError(log.read_text(errors="replace")[-4000:])
            time.sleep(0.005)
        return time.monotonic() - self.backend.started_at

    def submit(self, path: str) -> str:
        job_id = str(uuid.uuid4())
        token = self.client.token("t", ALICE, job_id)
        params = {"circuits": [_X], "shots": 1024, "meas_level": 2}
        response = self.client.upload(
            "upload",
            json.dumps({"job_id": job_id, "params": params}),
            token=token,
            path=f"{path}/jobs",
        )
        assert response.status_code == 200, response.text
        return job_id

    def wait_for(self, job_id: str, path: str) -> None:
        deadline = time.monotonic() + 120
        while True:
            response = self.client.call(
                "view",
                "GET",
                f"{path}/jobs/{job_id}",
                user=ADMIN,
                admin="true",
                should_record=False,
            )
            status = response.json()["status"]
            if status == "successful":
                return
            assert status in ("pending", "executing"), response.text
            assert time.monotonic() < deadline, response.text
            time.sleep(0.005)

    def measure(self) -> Dict[str, float]:
        figures = {"start (s)": self.wait_until_ready()}
        time.sleep(3)
        figures["RSS idle (MB)"] = _memory_mb(self.backend.process.pid)
        for device, path in _DEVICES.items():
            latencies = []
            # the first job of a process warms it
            self.wait_for(self.submit(path), path)
            for _ in range(_LATENCY_JOBS):
                started = time.monotonic()
                self.wait_for(self.submit(path), path)
                latencies.append((time.monotonic() - started) * 1000)
            latencies.sort()
            figures[f"{device} latency p50 (ms)"] = statistics.median(latencies)
            figures[f"{device} latency p95 (ms)"] = latencies[
                int(len(latencies) * 0.95)
            ]
            started = time.monotonic()
            queued = [self.submit(path) for _ in range(_QUEUED_JOBS)]
            for job_id in queued:
                self.wait_for(job_id, path)
            figures[f"{device} throughput (jobs/s)"] = _QUEUED_JOBS / (
                time.monotonic() - started
            )
        figures["RSS after jobs (MB)"] = _memory_mb(self.backend.process.pid)
        return figures


def measure(command: List[str]) -> Dict[str, float]:
    with tempfile.TemporaryDirectory(prefix="bcc-perf-") as folder:
        backend = Backend(command, Path(folder), overrides=_OVERRIDES)
        try:
            return Run(backend).measure()
        finally:
            backend.stop()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("bcc", help="the Rust bcc binary")
    parser.add_argument("--runs", type=int, default=3)
    args = parser.parse_args()
    os.environ["PYTHONUNBUFFERED"] = "1"
    commands = {
        "python": PYTHON_BACKEND,
        "rust": [str(Path(args.bcc).resolve()), "start"],
    }
    runs: Dict[str, List[Dict[str, float]]] = {name: [] for name in commands}
    for _ in range(args.runs):
        for name, command in commands.items():
            runs[name].append(measure(command))
            print(name, json.dumps(runs[name][-1]), file=sys.stderr, flush=True)
    print(f"{'':36}{'python':>12}{'rust':>12}")
    for figure in runs["python"][0]:
        python, rust = (
            statistics.median(run[figure] for run in runs[name]) for name in commands
        )
        print(f"{figure:36}{python:12.2f}{rust:12.2f}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
