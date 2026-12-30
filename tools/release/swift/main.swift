// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

// Uses all parts at once, as each has a library with Rust's own code in it: a circuit simulated, and a chip tuned while a
// cloud runs. It is run by check-swift.sh, in a folder with the files of a chip.

import Qrace
import QraceCloud
import QraceTuner

import struct QraceControl.Chip
import class QraceControl.Twin
import struct QraceControl.TwinOptions
import struct QraceControl.Wiring

var circuit = try QuantumCircuit(1, 1)
try circuit.x(0)
try circuit.measure(0, 0)
print("Qrace: \(try await simulate(circuit).getCounts())")

let config = """
    server = { url = "http://127.0.0.1:8011", address = "127.0.0.1:8011", folder = "files" }
    database.url = "sqlite://cloud.db"
    accounts.admins = ["ada@example.com"]
    """
let server = try await CloudServer(config: config)
let token = try await createToken(config: config, email: "ada@example.com", isForEverything: true)

let twin = try Twin(
    chip: Chip(contentsOfFile: "chip.toml"),
    wiring: Wiring(contentsOfFile: "wiring.toml"),
    options: TwinOptions(cluster: "cluster0")
)
defer { twin.stop() }
let session = try await Session(
    qubits: ["q06"],
    deviceConfig: DeviceConfig(contentsOfFile: "device_config.toml"),
    hardwareConfig: HardwareConfig(contentsOfFile: "hardware.json"),
    clusters: ["cluster0": twin.clusterAddress],
    nodeConfig: NodeConfig(contentsOfFile: "node_config.toml")
)
defer { session.close() }
for run in try await session.tune("rabi_oscillations") {
    print("QraceControl and QraceTuner: \(run.node)")
}

let me = try await Cloud(url: server.url, token: token).call("get_me") as? [String: Any]
print("QraceCloud: \(me?["email"] ?? "nobody")")
try await server.stop()
