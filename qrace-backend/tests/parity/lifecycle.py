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
"""Runs whole job lifecycles through `bcc start` and `python -m main start`, and reports
what differs

Run from the repository root, with the Rust binary built:

    cargo build --release -p bcc
    uv run python -m tests.parity.lifecycle target/release/bcc

Each backend serves system_test and sim_1q on the dummy clusters and simulators, with a
mock MSS. Jobs of every measurement level and return are uploaded and followed to their
end, as are a failing one, cancelled and deleted ones, a booking, a switch off and on and a
recalibration. Compared are each job as the API shows it, its result file, the events sent
to MSS, the job supervisor's log and the lines of the output that an operator may read.
Times, generated ids and measured values are masked.
"""

import argparse
import io
import json
import os
import re
import sys
import tempfile
import time
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any, Dict, List

import h5py

from .corpus import ADMIN, ALICE, BOB, Client, normalise
from .harness import FIXTURES, ROOT, Backend

PYTHON_BACKEND = [sys.executable, "-m", "main", "start"]
_QASM = 'OPENQASM 3.0;\ninclude "stdgates.inc";\n{body}\n'
_OVERRIDES = {
    "MAX_IDLE_TIME": "600",
    "LOG_LEVEL": "ERROR",
    # the simulators' own, whose sweeps are reduced and whose guesses fit their chips
    "CALIBRATION_NODE_CONFIG_FILE": FIXTURES / "chip_node_config.toml",
    "CALIBRATION_DEVICE_CONFIG_FILE": FIXTURES / "chip_calib_device_config.toml",
    "CALIBRATION_SPI_CONFIG_FILE": FIXTURES / "dummy_spi_config.calib.toml",
}


def _circuit(name: str, body: str, num_clbits: Any = 1) -> Dict[str, Any]:
    circuit = {"name": name, "qasm": _QASM.format(body=body), "metadata": {}}
    if num_clbits is not None:
        circuit["num_clbits"] = num_clbits
    return circuit


_X = _circuit("x", "bit[1] c;\nx $0;\nc[0] = measure $0;")
_DECLARED = _circuit("declared", "bit[3] c;\nc[2] = measure $0;", None)
_NOTHING = _circuit("nothing", "bit[1] c;\nx $0;")
_DEFCAL = _circuit(
    "defcal",
    'defcalgrammar "openpulse";\n'
    "defcal x $0 { play(q12_drive, gaussian(0.3, 40ns, 10ns)); }\n"
    "bit[1] c;\nx $0;\nc[0] = measure $0;",
)
_NO_PULSES = _circuit(
    "cal",
    'defcalgrammar "openpulse";\ncal { play(q12_drive, constant(0.1, 40ns)); }\n'
    "bit[1] c;\nc[0] = measure $0;",
)

# (label, device path, circuits, params, is pulse level)
_JOBS = [
    ("counts", "", [_X], {"meas_level": 2, "meas_return": "single"}, False),
    ("iq single", "", [_X], {"meas_level": 1, "meas_return": "single"}, False),
    ("iq averaged", "", [_X], {"meas_level": 1, "meas_return": "avg"}, False),
    ("two circuits", "", [_X, _DECLARED], {"meas_level": 2}, False),
    ("measures nothing", "", [_NOTHING], {}, False),
    ("defcal", "", [_DEFCAL], {"meas_level": 2}, True),
    ("cal block", "", [_NO_PULSES], {"meas_level": 1}, True),
    ("sim counts", "/sim_1q", [_X], {"meas_level": 2}, False),
    ("sim iq", "/sim_1q", [_X], {"meas_level": 1, "meas_return": "avg"}, False),
]


def _job_id(index: int) -> str:
    return f"bbbbbbbb-bbbb-4bbb-8bbb-{index:012d}"


class Lifecycle:
    """One backend's run"""

    def __init__(self, backend: Backend):
        self.backend = backend
        self.client = Client(backend)
        self.record: Dict[str, Any] = {"jobs": {}, "files": {}, "answers": {}}
        self.counter = 0

    def wait_for(self, what: str, is_done, timeout: float = 120) -> None:
        deadline = time.monotonic() + timeout
        while not is_done():
            if time.monotonic() > deadline or self.backend.process.poll() is not None:
                raise RuntimeError(f"gave up waiting for {what}:\n{self.log()[-4000:]}")
            time.sleep(0.05)

    def log(self) -> str:
        return (self.backend.folder / "api.log").read_text(errors="replace")

    def submit(self, label: str, device: str, circuits, params, pulse=False) -> str:
        self.counter += 1
        job_id = _job_id(self.counter)
        token = self.client.token("t", ALICE, job_id, pulse=pulse or None)
        job = {"job_id": job_id, "params": {"circuits": circuits, "shots": 8} | params}
        response = self.client.upload(
            f"upload {label}", json.dumps(job), token=token, path=f"{device}/jobs"
        )
        self.record["answers"][f"upload {label}"] = response.status_code
        return job_id

    def job(self, job_id: str, device: str = "") -> Dict[str, Any]:
        response = self.client.call(
            "view",
            "GET",
            f"{device}/jobs/{job_id}",
            user=ADMIN,
            admin="true",
            should_record=False,
        )
        return response.json() if response.status_code == 200 else {"status": None}

    def finish(self, label: str, job_id: str, device: str = "") -> None:
        self.wait_for(
            label,
            lambda: self.job(job_id, device).get("status") not in ("pending",),
        )
        # its stages are stamped after its status is
        time.sleep(0.5)
        self.keep(label, job_id, device)

    def keep(self, label: str, job_id: str, device: str = "") -> None:
        job = self.job(job_id, device)
        self.record["jobs"][label] = _masked_job(job, self.backend.port)
        if job.get("download_url"):
            path = job["download_url"].replace("http://localhost:8000", "")
            response = self.client.call(
                "file", "GET", path, user=ALICE, should_record=False
            )
            self.record["files"][label] = _describe_file(response)

    def answer(self, label: str, method: str, path: str, **kwargs) -> None:
        response = self.client.call(label, method, path, should_record=False, **kwargs)
        self.record["answers"][label] = (
            response.status_code,
            _masked(normalise(response.text)),
        )

    def run(self) -> None:
        self.wait_for("workers", lambda: self.log().count("worker is ready") >= 3)
        admin = {"user": ADMIN, "admin": "true"}
        for user, name in ((ALICE, "Alice"), (BOB, "Bob")):
            body = {"id": user, "name": name, "email": f"{name}@example.com"}
            self.answer(f"create {name}", "POST", "/users", body=body, **admin)

        for label, device, circuits, params, pulse in _JOBS:
            job_id = self.submit(label, device, circuits, params, pulse)
            self.finish(label, job_id, device)

        # while another books the device, jobs wait, and can be cancelled or deleted
        start = datetime.now(timezone.utc) + timedelta(seconds=2)
        booking = {
            "start_utc": start.isoformat(),
            "end_utc": (start + timedelta(seconds=8)).isoformat(),
        }
        self.answer("book", "POST", "/bookings", user=BOB, body=booking)
        time.sleep(2.5)
        cancelled = self.submit("cancelled", "", [_X], {})
        deleted = self.submit("deleted", "", [_X], {})
        waiting = self.submit("waits for the booking", "", [_X], {})
        time.sleep(1)
        self.keep("waiting", waiting)
        self.answer(
            "cancel",
            "POST",
            f"/jobs/{cancelled}/cancel",
            body={"reason": "not wanted"},
            user=ALICE,
        )
        self.answer("delete", "DELETE", f"/jobs/{deleted}", user=ALICE)
        self.finish("waits for the booking", waiting)
        self.keep("cancelled", cancelled)
        self.keep("deleted", deleted)

        self.answer("switch off", "POST", "/switch/off", **admin)
        self.submit("switched off", "", [_X], {})
        self.answer("switch on", "POST", "/switch/on", **admin)
        self.finish("after switch on", self.submit("after switch on", "", [_X], {}))

        # the one qubit of sim_1q, whose full recalibration on the twin succeeds
        self.answer("recalibrate", "POST", "/sim_1q/recalibration/init", **admin)

        def recalibrated() -> bool:
            response = self.client.call(
                "info",
                "GET",
                "/sim_1q/recalibration/info",
                should_record=False,
                **admin,
            )
            info = response.json()
            return info.get("previous_job_status") in ("finished", "failed")

        self.wait_for("recalibration", recalibrated, timeout=3600)
        self.answer(
            "recalibration info", "GET", "/sim_1q/recalibration/info", **admin
        )
        self.finish(
            "recalibrated",
            self.submit("recalibrated", "/sim_1q", [_X], {}),
            "/sim_1q",
        )

        # every event has been sent
        sent = -1
        while sent != len(self.backend.mss.events):
            sent = len(self.backend.mss.events)
            time.sleep(1)

    def collect(self) -> Dict[str, Any]:
        events: Dict[str, List[str]] = {}
        for event in self.backend.mss.events:
            frame = json.loads(event["frame"])
            events.setdefault(event["device"], []).append(_masked_event(frame))
        self.record["events"] = events
        logs = sorted((self.backend.folder / "storage").rglob("job_supervisor.log"))
        self.record["supervisor_log"] = [
            _masked(line) for path in logs for line in path.read_text().splitlines()
        ]
        self.record["output"] = sorted(
            {
                _masked(line.replace(str(self.backend.folder), "<folder>"))
                for line in self.log().splitlines()
                if re.search(r"^bcc:|\[(ERROR|WARNING|CRITICAL) *\]", line)
            }
        )
        return self.record


def _masked(text: str) -> str:
    text = normalise(text)
    text = re.sub(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d[.,\d]*Z?", "<time>", text)
    text = re.sub(r"\d{4}-\d\d-\d\d \d\d:\d\d:\d\d[.,]\d+", "<time>", text)
    return re.sub(r"127\.0\.0\.1:\d+", "127.0.0.1:PORT", text)


def _shape(value: Any) -> Any:
    """A measured value's type in place of it"""
    if isinstance(value, list):
        return [_shape(item) for item in value]
    if isinstance(value, str) and value.startswith("0x"):
        return "<hex>"
    if isinstance(value, float):
        return "<float>"
    return value


def _masked_job(job: Dict[str, Any], port: int) -> Any:
    job = json.loads(_masked(json.dumps(job).replace(str(port), "PORT")))
    result = job.get("result")
    if result and "memory" in result:
        result["memory"] = _shape(result["memory"])
    for name in ("estimated_duration", "actual_duration"):
        if job.get(name) is not None:
            job[name] = type(job[name]).__name__
    return job


def _describe_file(response) -> Any:
    """The result file's groups, datasets and attributes, without the measured values"""
    if response.status_code != 200:
        return (response.status_code, response.text)
    description: Dict[str, Any] = {}

    def visit(name, item):
        attributes = {
            key: _masked(str(value))
            for key, value in item.attrs.items()
            if key not in ("tuid", "execution_time")
        }
        if isinstance(item, h5py.Dataset):
            description[name] = (str(item.dtype), item.shape, attributes)
        else:
            description[name] = attributes

    with h5py.File(io.BytesIO(response.content), "r") as file:
        visit("/", file)
        file.visititems(visit)
    return description


def _masked_event(frame: Dict[str, Any]) -> str:
    text = _masked(json.dumps(frame, sort_keys=True))
    # measured values and the calibration's, which a recalibration measures
    text = re.sub(r'"0x[0-9a-f]+"', '"<hex>"', text)
    return re.sub(r"(?<=[:\[ ])-?\d+\.\d+(e-?\d+)?", "<float>", text)


def record(command: List[str]) -> Dict[str, Any]:
    with tempfile.TemporaryDirectory(prefix="bcc-lifecycle-") as folder:
        backend = Backend(command, Path(folder), overrides=_OVERRIDES)
        lifecycle = Lifecycle(backend)
        try:
            lifecycle.run()
            return lifecycle.collect()
        finally:
            backend.stop()


def compare(python: Any, rust: Any, path: str = "") -> List[str]:
    """Lists where two recordings differ"""
    if isinstance(python, dict) and isinstance(rust, dict):
        return [
            difference
            for key in sorted(set(python) | set(rust))
            for difference in compare(
                python.get(key, "<missing>"),
                rust.get(key, "<missing>"),
                f"{path}/{key}",
            )
        ]
    if isinstance(python, (list, tuple)) and isinstance(rust, (list, tuple)):
        if len(python) == len(rust):
            return [
                difference
                for index, (ours, theirs) in enumerate(zip(python, rust))
                for difference in compare(ours, theirs, f"{path}/{index}")
            ]
    if python == rust:
        return []
    return [f"{path}\n  python: {str(python)[:700]}\n  rust:   {str(rust)[:700]}"]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("bcc", help="the Rust bcc binary")
    parser.add_argument("--save", type=Path, help="write both recordings here")
    parser.add_argument("--only", choices=["python", "rust"])
    args = parser.parse_args()
    os.environ["PYTHONUNBUFFERED"] = "1"
    commands = {
        "python": PYTHON_BACKEND,
        "rust": [str(Path(args.bcc).resolve()), "start"],
    }
    if args.only:
        print(json.dumps(record(commands[args.only]), indent=1, default=str))
        return 0
    recordings = {name: record(command) for name, command in commands.items()}
    text = json.dumps(recordings, indent=1, default=str)
    if args.save:
        args.save.write_text(text)
    recordings = json.loads(text)
    differences = compare(recordings["python"], recordings["rust"])
    print("\n".join(differences))
    print(f"{len(recordings['python']['jobs'])} jobs, {len(differences)} differences")
    return 1 if differences else 0


if __name__ == "__main__":
    sys.exit(main())
