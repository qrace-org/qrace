// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

import Alqontrol
import Foundation
import Testing

/// What several tasks do at the same time.
@Suite(.longCallLimit)
struct TaskTests {
    @Test("Simulations hold up no other task, though there is one for each core")
    func holdsUpNoTask() async throws {
        let circuit = try Circuits.makeLayers(16, 60)
        let count = ProcessInfo.processInfo.activeProcessorCount

        let finished = try await withThrowingTaskGroup(of: String.self) { group in
            for _ in 0..<count {
                group.addTask {
                    _ = try await getStatevector(circuit)
                    return "simulation"
                }
            }
            // Asked for once the simulations have had the time to start.
            try await Task.sleep(for: .milliseconds(20))
            group.addTask { "other task" }
            return try await group.reduce(into: []) { $0.append($1) }
        }

        #expect(finished.count == count + 1)
        #expect(finished.first == "other task")
    }

    @Test("A circuit that is changed while it is simulated is simulated as it was")
    func simulatesCircuitAsItWas() async throws {
        var circuit = try QuantumCircuit(1, 1)
        try circuit.measure(0, 0)

        for _ in 0..<20 {
            let sent = circuit
            async let result = simulate(sent)
            var changed = circuit
            try changed.x(0)
            try changed.measure(0, 0)

            #expect(try await result.getCounts() == ["0": 1024])
            #expect(try await simulate(changed).getCounts() == ["1": 1024])
        }
    }

    @Test("Several tasks read one circuit, one state and one target")
    func sharesValues() async throws {
        let circuit = try Circuits.makeBellPair()
        let state = try await getStatevector(try qft(10))
        let target = try Target(numQubits: 2, couplingMap: [(0, 1)], basisGates: ["rx", "rz", "cz"])
        let options = SimulationOptions(seed: 7)
        let expected = try await simulate(circuit, options: options)

        try await withThrowingTaskGroup(of: Bool.self) { group in
            for _ in 0..<50 {
                group.addTask {
                    let result = try await simulate(circuit, options: options)
                    let fitted = try await transpile(circuit, target: target)
                    return result == expected && state.probabilities().count == 1024 && target.qubits == [0, 1]
                        && fitted.circuit.numQubits == 2
                }
            }
            for try await isExpected in group {
                #expect(isExpected)
            }
        }
    }

    @Test("An error is read on the thread that failed")
    func readsErrorsByThread() async {
        await withTaskGroup(of: Int.self) { group in
            for (program, line) in [("¤", 1), ("qubit q;\n\n  ¤", 3)] {
                group.addTask {
                    (0..<200).count { _ in
                        let error = #expect(throws: AlqontrolError.self) { try QuantumCircuit(qasm: program) }
                        return error?.line != line
                    }
                }
            }
            for await misplaced in group {
                #expect(misplaced == 0)
            }
        }
    }

    @Test("A task that is cancelled starts no simulation")
    func startsNothingOnceCancelled() async throws {
        let circuit = try Circuits.makeBellPair()

        let task = Task {
            withUnsafeCurrentTask { $0?.cancel() }
            return try await simulate(circuit)
        }

        await #expect(throws: CancellationError.self) { try await task.value }
    }
}
