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
"""Measures the Python API and the Rust one side by side: the time each takes to start,
its memory, and the latency and throughput of a few endpoints

Usage, from the repository's root:

    cargo build --release -p bcc
    uv run --frozen python -m dev.perf.rust_api target/release/bcc

Each API serves a fresh database with a mock MSS. The requests are signed before they are
timed, so that the client costs little.
"""

import argparse
import asyncio
import json
import statistics
import subprocess
import tempfile
import time
import uuid
from pathlib import Path
from typing import Dict, List, Tuple

from tests.parity.corpus import ALICE
from tests.parity.harness import FIXTURES, Backend, decrypt_token, mss_sign
from tests.parity.run import PYTHON_API

_BOUNDARY = "perf"
_STARTS = 5


def signed(method: str, path: str, body: bytes = b"", user: str = ALICE) -> bytes:
    """Builds a request MSS signed"""
    request_id, timestamp = str(uuid.uuid4()), str(time.time())
    route = path.split("?")[0]
    message = f"{user}|{request_id}|{timestamp}||{method}|{route}"
    headers = {
        "x-mss-user-id": user,
        "x-mss-request-id": request_id,
        "x-mss-timestamp": timestamp,
        "x-mss-signature": mss_sign(message),
    }
    if body:
        headers["content-type"] = "application/json"
    return build(method, path, headers, body)


def build(method: str, path: str, headers: Dict[str, str], body: bytes = b"") -> bytes:
    """Builds an HTTP/1.1 request"""
    headers = {"host": "localhost", "content-length": str(len(body))} | headers
    lines = "".join(f"{name}: {value}\r\n" for name, value in headers.items())
    return f"{method} {path} HTTP/1.1\r\n{lines}\r\n".encode() + body


async def exchange(reader, writer, request: bytes) -> Tuple[int, bytes]:
    """Sends one request on a kept connection and reads its answer"""
    writer.write(request)
    await writer.drain()
    head = await reader.readuntil(b"\r\n\r\n")
    status = int(head.split(b" ", 2)[1])
    length = 0
    for line in head.lower().split(b"\r\n"):
        if line.startswith(b"content-length:"):
            length = int(line.split(b":")[1])
    return status, await reader.readexactly(length)


async def load(port: int, requests: List[bytes], connections: int):
    """Sends the requests over so many connections

    Returns:
        the requests per second and each request's latency in seconds
    """
    queue = iter(requests)
    latencies: List[float] = []

    async def worker():
        reader, writer = await asyncio.open_connection("127.0.0.1", port)
        for request in queue:
            started = time.perf_counter()
            status, body = await exchange(reader, writer, request)
            latencies.append(time.perf_counter() - started)
            if status != 200:
                raise RuntimeError(f"{status}: {body!r}")
        writer.close()

    started = time.perf_counter()
    await asyncio.gather(*(worker() for _ in range(connections)))
    return len(requests) / (time.perf_counter() - started), latencies


def resident_mib(pid: int) -> float:
    """Gets the resident memory of a process and its children in MiB"""
    table = subprocess.check_output(["ps", "-axo", "pid=,ppid=,rss="], text=True)
    rows = [tuple(map(int, line.split())) for line in table.splitlines()]
    family = {pid}
    for _ in range(3):
        family |= {child for child, parent, _ in rows if parent in family}
    return sum(rss for child, _, rss in rows if child in family) / 1024


def publish(backend: Backend) -> None:
    """Gives the device its properties, as a worker would"""
    info = json.loads((FIXTURES / "static_properties.json").read_text())
    calibration = json.loads((FIXTURES / "dynamic_properties.json").read_text())
    calibration["last_calibrated"] = "2030-01-01T00:00:00.000000Z"
    backend.query(
        "INSERT OR REPLACE INTO device_parameters VALUES (?, ?, ?)",
        ("system_test", json.dumps(info), json.dumps(calibration)),
    )


def uploads(backend: Backend, count: int) -> List[bytes]:
    """Builds uploads of so many jobs, each with its token"""
    circuit = {
        "name": "bell",
        "qasm": 'OPENQASM 3.0;\ninclude "stdgates.inc";\nbit[2] c;\n'
        "h $0;\ncz $0, $1;\nc[0] = measure $0;\nc[1] = measure $1;\n",
        "num_clbits": 2,
        "metadata": {},
    }
    tokens = []
    for _ in range(count):
        job_id = str(uuid.uuid4())
        body = json.dumps({"user_id": ALICE, "job_id": job_id}).encode()
        tokens.append((job_id, signed("POST", "/token", body)))

    async def fetch():
        reader, writer = await asyncio.open_connection("127.0.0.1", backend.port)
        answers = [await exchange(reader, writer, request) for _, request in tokens]
        writer.close()
        return answers

    requests = []
    for (job_id, _), (_, answer) in zip(tokens, asyncio.run(fetch())):
        token = decrypt_token(json.loads(answer)["access_token"])
        params = {"circuits": [circuit] * 10, "shots": 1024}
        job = json.dumps({"job_id": job_id, "params": params})
        content = (
            f"--{_BOUNDARY}\r\nContent-Disposition: form-data; "
            f'name="upload_file"; filename="job.json"\r\n\r\n{job}\r\n'
            f"--{_BOUNDARY}--\r\n"
        ).encode()
        headers = {
            "authorization": f"Bearer {token}",
            "content-type": f"multipart/form-data; boundary={_BOUNDARY}",
        }
        requests.append(build("POST", "/jobs", headers, content))
    return requests


def measure(command: List[str]) -> Dict[str, float]:
    """Starts an API and measures it"""
    results: Dict[str, float] = {}
    starts = []
    for _ in range(_STARTS):
        with tempfile.TemporaryDirectory() as folder:
            backend = Backend(command, Path(folder))
            starts.append(backend.ready_after)
            backend.stop()
    results["start s"] = statistics.median(starts)

    with tempfile.TemporaryDirectory() as folder:
        backend = Backend(command, Path(folder))
        try:
            publish(backend)
            results["RSS idle MiB"] = resident_mib(backend.process.pid)
            endpoints = {
                "GET /health": lambda n: [build("GET", "/health", {})] * n,
                "GET /switch/status": lambda n: [
                    signed("GET", "/switch/status") for _ in range(n)
                ],
                "GET /static-properties": lambda n: [
                    signed("GET", "/static-properties") for _ in range(n)
                ],
                "GET /jobs (100 stored)": lambda n: [
                    signed("GET", "/jobs") for _ in range(n)
                ],
                "POST /jobs (10 circuits)": lambda n: uploads(backend, n),
            }
            asyncio.run(load(backend.port, uploads(backend, 100), 4))
            for name, make in endpoints.items():
                count = 300 if name.startswith("POST") else 1000
                asyncio.run(load(backend.port, make(50), 1))
                _, latencies = asyncio.run(load(backend.port, make(count), 1))
                cuts = statistics.quantiles(latencies, n=100)
                results[f"{name} p50 ms"] = cuts[49] * 1000
                results[f"{name} p99 ms"] = cuts[98] * 1000
                rate, _ = asyncio.run(load(backend.port, make(count), 16))
                results[f"{name} req/s x16"] = rate
            results["RSS after load MiB"] = resident_mib(backend.process.pid)
        finally:
            backend.stop()
    return results


def main() -> None:
    """Prints both APIs' measurements side by side"""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("bcc", help="the release build of the Rust bcc binary")
    args = parser.parse_args()
    python = measure(PYTHON_API)
    rust = measure([str(Path(args.bcc).resolve()), "serve"])
    print(f"{'':40}{'python':>12}{'rust':>12}")
    for name, value in python.items():
        print(f"{name:40}{value:12.2f}{rust[name]:12.2f}")


if __name__ == "__main__":
    main()
