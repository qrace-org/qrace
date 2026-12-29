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

// Entangles two qubits of a chip that the twin plays, so that it needs no hardware. The files it
// reads are in crates/twin/twin/examples/data, and are looked for where it is run.

import QraceControl

let program = """
    include "stdgates.inc";
    qubit[2] q;
    bit[2] c;
    reset q;
    h q[0];
    cx q[0], q[1];
    c = measure q;
    """
let device = try DeviceConfig(contentsOfFile: "device.json")
let hardware = try HardwareConfig(contentsOfFile: "hardware.json")
let options = CompileOptions(repetitions: 200)
let compiled = try compile(program, device: device, hardware: hardware, options: options)

let chip = try Chip(contentsOfFile: "chip.toml")
let wiring = try Wiring(contentsOfFile: "wiring.toml")
let twin = try Twin(chip: chip, wiring: wiring, options: TwinOptions(seed: 7))
defer { twin.stop() }
let cluster = try await Cluster.connect(to: twin.clusterAddress)
for instructions in compiled.clusters.values {
    let results = try await cluster.run(instructions)
    for (bit, result) in results.sorted(by: { $0.key < $1.key }) {
        if case .thresholded(let bits) = result.values {
            let ones = bits.count { $0 == 1 }
            print("\(bit) was 1 in \(ones) of \(result.repetitions) runs")
        }
    }
}
