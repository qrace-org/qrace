# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Checks a minimal backend: starts it, sends it the programs of jobs/ and looks at the counts.

    python check.py COMMAND [ARGUMENT...]

The command starts the backend. It is given the folder of a chip and a port after its own arguments.
The backend must still answer after each program and request that it cannot serve.
"""

import json
import socket
import struct
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import urlsplit
from urllib.request import Request, urlopen

FOLDER = Path(__file__).resolve().parent
CHIP = FOLDER.parents[1] / "crates/tuner/tests/chips/two_transmons"
SHOTS = 500
# A calibration to a CZ takes the longest.
TIMEOUT = 300.0
BROKEN_REQUESTS = [
    b"\r\n\r\n",
    b"GET\r\n\r\n",
    b"GET ? HTTP/1.1\r\nHost: localhost\r\n\r\n",
    b"GET // HTTP/1.1\r\nHost: localhost\r\n\r\n",
    b"GET /jobs/0 HTTP/1.1\r\nHost: localhost\r\n\r\n",
    b"POST /jobs?shots=%FF\xff HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\n\r\n",
    b"POST /jobs HTTP/1.1\r\nHost: localhost\r\nContent-Length: 1000\r\n\r\nbit[1] c;",
    b"POST /jobs HTTP/1.1\r\nHost: localhost\r\nContent-Length: -1\r\n\r\n",
    b"POST /jobs HTTP/1.1\r\nHost: localhost\r\nContent-Length: 99999999999999999999\r\n\r\n",
]


def main() -> None:
    """Checks the backend that the command line starts."""
    port = get_free_port()
    with tempfile.TemporaryFile("w+") as log:
        command = [*sys.argv[1:], str(CHIP), str(port)]
        backend = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=log)
        try:
            check(f"http://localhost:{port}")
        finally:
            backend.kill()
            backend.wait()
            log.seek(0)
            errors = log.read()
            print(errors, file=sys.stderr)
    assert "a calibration failed" not in errors


def check(url: str) -> None:
    """Checks each answer of a backend."""
    wait_until_up(url)
    one = run_job(url, "one.qasm")
    assert get_share(one["counts"], 0) > 0.85, one
    assert get_share(one["counts"], 1) < 0.15, one
    print("ok      a calibrated gate")

    for name in ("bell.qasm", "bell-turned.qasm"):
        bell = run_job(url, name)["counts"]
        assert bell.get("00", 0) + bell.get("11", 0) > 0.75 * SHOTS, (name, bell)
        assert min(bell.get("00", 0), bell.get("11", 0)) > 0.25 * SHOTS, (name, bell)
    print("ok      two qubits entangled by a calibrated CZ")

    rabi = [get_share(run_job(url, "pulse.qasm")["counts"], bit) for bit in range(10)]
    assert rabi[0] < 0.15 and rabi[5] > 0.85 and rabi[9] < 0.4, rabi
    print("ok      pulses of a program's own:", " ".join(f"{share:.2f}" for share in rabi))

    for name, reason in [
        ("wrong.qasm", "teleport"),
        ("gap.qasm", "each bit"),
        ("silent.qasm", "each bit"),
    ]:
        job = run_job(url, name)
        assert job["status"] == "failed" and reason in job["error"], job
    print("ok      programs that are refused")

    properties = send(url, "GET", "/dynamic-properties")
    assert set(properties["transmons"]) == {"q06", "q07"}, properties
    assert set(properties["couplers"]) == {"q06_q07"}, properties
    assert send(url, "POST", "/recalibration/init") == {"status": "pending"}
    assert get_share(run_job(url, "one.qasm")["counts"], 0) > 0.85
    assert send(url, "GET", "/dynamic-properties") != properties, "nothing was calibrated again"
    print("ok      a new calibration")

    for method, path, status in [
        ("GET", "/jobs/99", 404),
        ("GET", "/jobs/x", 404),
        ("GET", "/jobs/-1", 404),
        ("GET", "/nowhere", 404),
        ("POST", "/nowhere", 404),
        ("POST", "/jobs?shots=many", 400),
        ("POST", "/jobs?shots=-5", 400),
    ]:
        assert get_refusal(url, method, path) == status, (method, path)
    print("ok      requests that are refused")

    for request in BROKEN_REQUESTS:
        send_and_leave(url, request)
        assert send(url, "GET", "/health") == {"status": "ok"}, request
    print("ok      requests that are broken off")


def run_job(url: str, name: str) -> dict:
    """Sends a program of jobs/, and waits for what comes of it."""
    program = (FOLDER / "jobs" / name).read_bytes()
    job = send(url, "POST", f"/jobs?shots={SHOTS}", program)
    end = time.monotonic() + TIMEOUT
    while job["status"] in ("pending", "executing"):
        assert time.monotonic() < end, f"{name} takes too long"
        time.sleep(0.05)
        job = send(url, "GET", f"/jobs/{job['job_id']}")
    if job["status"] == "successful":
        assert sum(job["counts"].values()) == SHOTS, job
    return job


def get_share(counts: dict, bit: int) -> float:
    """Gives the share of the shots in which a bit was 1. Bit 0 is the last character."""
    ones = sum(count for bits, count in counts.items() if bits[-1 - bit] == "1")
    return ones / sum(counts.values())


def get_refusal(url: str, method: str, path: str) -> int:
    """Gives the status that a request is refused with."""
    try:
        send(url, method, path)
    except HTTPError as error:
        assert "error" in json.load(error)
        return error.code
    raise AssertionError(f"{method} {path} is not refused")


def wait_until_up(url: str) -> None:
    """Waits until the backend answers."""
    end = time.monotonic() + TIMEOUT
    while True:
        try:
            assert send(url, "GET", "/health") == {"status": "ok"}
            return
        except URLError:
            assert time.monotonic() < end, "the backend does not start"
            time.sleep(0.1)


def send(url: str, method: str, path: str, body: bytes = b"") -> dict:
    """Sends a request, and gives the JSON of the answer."""
    request = Request(url + path, data=body if method == "POST" else None, method=method)
    with urlopen(request, timeout=TIMEOUT) as response:
        return json.load(response)


def send_and_leave(url: str, request: bytes) -> None:
    """Sends a request as it is, and closes the connection without reading the answer."""
    with socket.create_connection(("localhost", urlsplit(url).port)) as client:
        client.sendall(request)
        # To close is to reset the connection, so the backend fails to write its answer.
        client.setsockopt(socket.SOL_SOCKET, socket.SO_LINGER, struct.pack("ii", 1, 0))


def get_free_port() -> int:
    """Gives a port that nothing listens on."""
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        return listener.getsockname()[1]


if __name__ == "__main__":
    main()
