# This code is part of rfqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Writes what tergite-twin's own cluster acquires from the programs of rfqontrol-twin's tests.

rfqontrol compiles each program and runs it, as it runs one on any cluster, on a `TwinCluster`
behind a TCP socket, with the chip and wiring of rfqontrol-twin's tests. A test runs the same
programs on rfqontrol-twin and compares what the two acquire.

Run with the path of a checkout of tergite-twin, and rfqontrol's Python package installed:

    python twin_cluster.py ../../../tergite-twin
"""

import json
import socketserver
import sys
import threading
import tomllib
from pathlib import Path

from qblox_dummy_server import ClientHandler

import rfqontrol
from rfqontrol.qblox import Cluster, CompiledInstructions, HardwareConfig

DATA = Path(__file__).parents[2] / "crates/rfqontrol-twin/tests/data"
FIXTURE = DATA.parent / "fixtures/twin_cluster.json"
PROGRAMS = ("rabi", "t1", "ramsey")
MODULES = {2: "QCM_RF", 4: "QRM_RF"}
SHOTS = 4000
TIMEOUT = 600.0


def main(checkout: str) -> None:
    sys.path.insert(0, checkout)
    from tergite_twin import TergiteTwin
    from tergite_twin.chip import TwinChip
    from tergite_twin.instruments import TwinCluster
    from tergite_twin.wiring import Wiring

    cluster = TwinCluster(chip=TwinChip(**read_toml("chip.toml")), modules=MODULES)
    twin = TergiteTwin(components={"cluster": cluster}, wiring=Wiring(**read_toml("wiring.toml")))
    device = rfqontrol.DeviceConfig.from_file(DATA / "device_config.yaml")
    hardware = HardwareConfig.from_file(DATA / "hardware_config.json")

    with twin, serve(cluster._transport) as server, Cluster.connect(get_address(server), TIMEOUT) as client:
        readings = {
            name: run(client, rfqontrol.compile((DATA / f"cluster/{name}.qasm").read_text(), device, hardware, SHOTS))
            for name in PROGRAMS
        }
        server.shutdown()

    fixture = {"shots": SHOTS, "readings": readings}
    FIXTURE.write_text(json.dumps(fixture, indent=1) + "\n")


def read_toml(name: str) -> dict:
    return tomllib.loads((DATA / name).read_text())


def serve(transport) -> socketserver.ThreadingTCPServer:
    """Puts a cluster's transport behind a TCP socket on a free local port."""
    server = socketserver.ThreadingTCPServer(("127.0.0.1", 0), ClientHandler)
    server.daemon_threads = True
    server.transport = transport
    server.lock = threading.Lock()
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def get_address(server: socketserver.ThreadingTCPServer) -> str:
    host, port = server.server_address
    return f"{host}:{port}"


def run(client: Cluster, compiled: CompiledInstructions) -> list[list[float]]:
    """Runs a program of captures `c[0]`, `c[1]` and so on, and gives the mean of each over
    the shots, as its real and imaginary parts."""
    instructions = compiled.clusters["cluster"]
    client.prepare(instructions)
    client.start(instructions)
    client.wait_done(instructions, TIMEOUT)
    results = client.get_results(instructions)
    values = [results[f"c[{index}]"].values for index in range(len(results))]
    means = [sum(points) / len(points) for points in values]
    return [[mean.real, mean.imag] for mean in means]


if __name__ == "__main__":
    main(sys.argv[1])
