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

// A circuit gives the same counts simulated and on qrace-control's twin of a chip. It is run in the folder of that chip,
// examples/twin.

import Qrace
import Foundation
import QraceControl

let shots = 500

/// The most shots that may differ: the gates and the readout are as good as a chip's.
let maxDifference = shots / 10

let programs = [
    "h q[0]; cx q[0], q[1]; c = measure q;",
    "h q[0]; cx q[0], q[1]; h q; c = measure q;",
    "h q; x q[0]; cz q[0], q[1]; x q[0]; h q; x q; cz q[0], q[1]; x q; h q; c = measure q;",
    "h q[0]; c[0] = measure q[0]; if (c[0]) { x q[1]; } c[1] = measure q[1];",
]

/// Fits a circuit to the chip, runs it there, and counts what it measured.
func runOnTwin(_ circuit: QuantumCircuit) async throws -> Counts {
    let target = try Target(deviceConfig: try String(contentsOfFile: "device.json", encoding: .utf8))
    let fitted = try await transpile(circuit, target: target).circuit

    let device = try DeviceConfig(contentsOfFile: "device.json")
    let hardware = try HardwareConfig(contentsOfFile: "hardware.json")
    let options = CompileOptions(repetitions: shots)
    let compiled = try compile(fitted.toQASM(), device: device, hardware: hardware, options: options)

    let chip = try Chip(contentsOfFile: "chip.toml")
    let wiring = try Wiring(contentsOfFile: "wiring.toml")
    let twin = try Twin(chip: chip, wiring: wiring, options: TwinOptions(seed: 7))
    defer { twin.stop() }
    let cluster = try await Cluster.connect(to: twin.clusterAddress)
    let results = try await cluster.run(compiled.clusters["cluster"]!, timeout: .seconds(60))
    let measured = results.compactMapValues { result -> [Double]? in
        if case .thresholded(let bits) = result.values { bits } else { nil }
    }
    return try getCountsOfShots(fitted, measured)
}

/// Counts how many shots of one run would need another value for its counts to be the other's.
func countDifferingShots(_ counts: Counts, _ others: Counts) -> Int {
    counts.reduce(0) { $0 + max(0, $1.value - others[$1.key, default: 0]) }
}

var failed = 0
for statements in programs {
    let program = "include \"stdgates.inc\"; qubit[2] q; bit[2] c; \(statements)"
    let circuit = try QuantumCircuit(qasm: program)
    let options = SimulationOptions(shots: shots, seed: 1)

    let simulated = try await simulate(circuit, options: options).getCounts()
    let differing = countDifferingShots(simulated, try await runOnTwin(circuit))

    let isAlike = differing <= maxDifference
    failed += isAlike ? 0 : 1
    print("\(isAlike ? "ok      " : "FAILED  ")\(differing) shots differ: \(statements)")
}
print("\(programs.count - failed) passed, \(failed) failed")
exit(failed == 0 ? 0 : 1)
