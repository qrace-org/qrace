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

"""A minimal quantum backend: calibrates a chip, and runs OpenQASM 3 programs sent to it over HTTP.

    python backend.py CHIP_FOLDER [PORT] [CLUSTER_ADDRESS SPI_PORT]

Without the address of a cluster and the port of the SPI rack that biases the coupler, it starts a twin of the chip.
"""

import cmath
import json
import sys
from collections import Counter
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from queue import Queue
from threading import Lock, Thread
from urllib.parse import parse_qs, urlsplit

from qrace import control
from qrace.control.qblox import Cluster, HardwareConfig
from qrace.tuner import DeviceConfig, NodeConfig, Session, SpiConfig
from qrace.twin import Chip, Twin, Wiring

QUBITS = ["q06", "q07"]
COUPLERS = ["q06_q07"]
CLUSTER = "cluster0"
LAST_NODE = "cz_local_phases"
READOUT_SHOTS = 200
UNMEASURED = "a program must measure each bit of c"
HEADER = 'OPENQASM 3;\ndefcalgrammar "openpulse";\ninclude "device.inc";\n'
READ_ZEROS = "bit[2] c; reset $0; reset $1; c[0] = measure $0; c[1] = measure $1;"
READ_ONES = "bit[2] c; reset $0; reset $1; x $0; x $1; c[0] = measure $0; c[1] = measure $1;"


class Device:
    """The chip: its calibrations, as OpenPulse, and the cluster that plays them."""

    def __init__(self, folder: Path, address: str, spi_port: str) -> None:
        """Reads what is known of the chip before it is calibrated."""
        self.address = address
        self.spi_port = spi_port
        self.device_config = DeviceConfig.from_file(folder / "device_config.toml")
        self.node_config = NodeConfig.from_file(folder / "node_config.toml")
        self.spi_config = SpiConfig.from_file(folder / "spi_config.toml")
        self.hardware_config = HardwareConfig.from_file(folder / "hardware.json")
        self.properties = "{}"
        self.calibrations = ""

    def calibrate(self) -> None:
        """Tunes the qubits and their CZ, then the readout that tells a 0 from a 1."""
        with Session.open(
            qubits=QUBITS,
            couplers=COUPLERS,
            device_config=self.device_config,
            node_config=self.node_config,
            spi_config=self.spi_config,
            spi_port=self.spi_port,
            hardware_config=self.hardware_config,
            clusters={CLUSTER: self.address},
        ) as session:
            session.tune(LAST_NODE)
            self.properties = session.device_state.to_json()
            self.calibrations = session.device_file
        self.calibrate_readout()

    def calibrate_readout(self) -> None:
        """Has each `measure` give a bit, by the line halfway between the points of 0 and of 1."""
        zeros = self.run(HEADER + READ_ZEROS, READOUT_SHOTS)
        ones = self.run(HEADER + READ_ONES, READOUT_SHOTS)
        for index in range(len(QUBITS)):
            zero, one = get_mean(zeros[index]), get_mean(ones[index])
            rotation = -cmath.phase(one - zero)
            threshold = ((zero + one) / 2 * cmath.exp(1j * rotation)).real
            self.calibrations = set_threshold(self.calibrations, index, rotation, threshold)

    def run(self, program: str, shots: int) -> list:
        """Runs a program, and gives what it measured into each bit of its register `c`."""
        compiled = control.compile(
            program,
            control.DeviceConfig(name="chip"),
            self.hardware_config,
            repetitions=shots,
            includes={"device.inc": self.calibrations},
        )
        instructions = compiled.clusters[CLUSTER]
        with Cluster.connect(self.address) as cluster:
            cluster.prepare(instructions)
            cluster.start(instructions)
            cluster.wait_done(instructions)
            results = cluster.get_results(instructions)
        labels = [f"c[{index}]" for index in range(len(results))]
        if not labels or any(label not in results for label in labels):
            raise ValueError(UNMEASURED)
        return [results[label].values for label in labels]


class Backend:
    """The jobs, and the one worker that does them in turn, as the chip does one thing at a time."""

    def __init__(self, device: Device) -> None:
        """Calibrates the device before any job."""
        self.device = device
        self.jobs = []
        self.lock = Lock()
        self.queue = Queue()
        self.queue.put(device.calibrate)
        Thread(target=self.work, daemon=True).start()

    def work(self) -> None:
        """Does the tasks of the queue, for ever."""
        while True:
            task = self.queue.get()
            try:
                task()
            except Exception as error:  # noqa: BLE001 (the jobs after it are to run)
                print(f"a calibration failed: {error}", file=sys.stderr)

    def add_job(self, program: str, shots: int) -> dict:
        """Puts a program in the queue."""
        with self.lock:
            job = {"job_id": len(self.jobs), "status": "pending"}
            self.jobs.append(job)
        self.queue.put(lambda: self.run_job(job["job_id"], program, shots))
        return job

    def run_job(self, job_id: int, program: str, shots: int) -> None:
        """Runs a job's program, and keeps its counts, or why it has none."""
        self.jobs[job_id] = {"job_id": job_id, "status": "executing"}
        try:
            result = {"status": "successful", "counts": count_bits(self.device.run(program, shots))}
        except Exception as error:  # noqa: BLE001 (it is told to who sent the job)
            result = {"status": "failed", "error": str(error)}
        self.jobs[job_id] = {"job_id": job_id, **result}


class Handler(BaseHTTPRequestHandler):
    """Answers a request."""

    backend: Backend

    def do_GET(self) -> None:
        """Gives a job, or how the device is."""
        path = urlsplit(self.path).path
        if path == "/health":
            self.reply(200, {"status": "ok"})
        elif path == "/dynamic-properties":
            self.reply(200, json.loads(self.backend.device.properties))
        elif path.startswith("/jobs/") and is_job(path[6:], self.backend.jobs):
            self.reply(200, self.backend.jobs[int(path[6:])])
        else:
            self.reply(404, {"error": f"there is no {path}"})

    def do_POST(self) -> None:
        """Takes a job, or asks for a calibration."""
        url = urlsplit(self.path)
        body = self.rfile.read(int(self.headers.get("Content-Length", 0))).decode()
        if url.path == "/jobs":
            shots = parse_qs(url.query).get("shots", ["1000"])[0]
            if shots.isdecimal():
                self.reply(201, self.backend.add_job(body, int(shots)))
            else:
                self.reply(400, {"error": f"shots is no number: {shots}"})
        elif url.path == "/recalibration/init":
            self.backend.queue.put(self.backend.device.calibrate)
            self.reply(202, {"status": "pending"})
        else:
            self.reply(404, {"error": f"there is no {url.path}"})

    def reply(self, status: int, value: dict) -> None:
        """Sends a value as JSON."""
        body = json.dumps(value).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def main() -> None:
    """Serves the chip that the command line names."""
    folder = Path(sys.argv[1])
    port = int(sys.argv[2]) if len(sys.argv) > 2 else 8000
    if len(sys.argv) > 3:
        serve(Device(folder, sys.argv[3], sys.argv[4]), port)
        return
    chip, wiring = Chip.from_file(folder / "chip.toml"), Wiring.from_file(folder / "wiring.toml")
    with Twin.start(chip, wiring, cluster=CLUSTER) as twin:
        serve(Device(folder, twin.cluster_address, twin.rack_addresses["spi"]), port)


def serve(device: Device, port: int) -> None:
    """Answers requests until the program is stopped."""
    Handler.backend = Backend(device)
    print(f"listening on http://localhost:{port}", flush=True)
    ThreadingHTTPServer(("127.0.0.1", port), Handler).serve_forever()


def set_threshold(calibrations: str, qubit: int, rotation: float, threshold: float) -> str:
    """Has a qubit's readout turned, and compared with a threshold, by the cluster itself."""
    start = f"return capture_v1(q{qubit}_acquire, "
    before, after = calibrations.split(start)
    duration, rest = after.split(")", 1)
    capture = f"return capture_v2(q{qubit}_acquire, {duration}, {rotation}, {threshold})"
    return before + capture + rest


def get_mean(points: tuple) -> complex:
    """Gives the middle of the points of all shots."""
    return sum(points) / len(points)


def count_bits(bits: list) -> dict:
    """Counts the shots of each outcome. Bit 0 is the last character, as in Qiskit."""
    return dict(Counter("".join(str(int(bit)) for bit in reversed(shot)) for shot in zip(*bits)))


def is_job(name: str, jobs: list) -> bool:
    """Whether a name is the number of a job."""
    return name.isdecimal() and int(name) < len(jobs)


if __name__ == "__main__":
    main()
