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
import Testing

@Suite(.longCallLimit)
struct TranspileTests {
    @Test("A fitted circuit has the gates of the target only, on qubits it couples")
    func fits() async throws {
        var circuit = try QuantumCircuit(3)
        try circuit.h(0)
        try circuit.cx(0, 1)
        try circuit.cx(0, 2)
        let options = TranspileOptions(shouldResetQubits: false)

        let fitted = try await transpile(circuit, target: try makeRow(), options: options)

        #expect(try Set(fitted.circuit.countOps().keys).isSubset(of: ["rx", "ry", "rz", "cz"]))
        let program = fitted.circuit.toQASM()
        #expect(!program.contains("cz $0, $2"))
        #expect(!program.contains("cz $2, $0"))
        let probabilities = try await getStatevector(fitted.circuit).probabilities()
        #expect(abs(probabilities[0] - 0.5) <= 1e-9)
        #expect(abs(probabilities[7] - 0.5) <= 1e-9)
    }

    @Test("A circuit is fitted from the qubits it is told, and reset unless told otherwise")
    func takesLayout() async throws {
        let options = TranspileOptions(optimizationLevel: 0, initialLayout: [2, 1])

        let fitted = try await transpile(try Circuits.makeBellPair(), target: try makeRow(), options: options)

        #expect(fitted.initialLayout == [2, 1])
        #expect(try fitted.circuit.countOps()["reset"] == 2)
    }

    @Test("A target gives its qubits and couplings")
    func readsTarget() throws {
        let target = try makeRow()

        #expect(target.qubits == [0, 1, 2])
        #expect(target.couplingMap.map(\.0) == [0, 1])
        #expect(target.couplingMap.map(\.1) == [1, 2])
    }

    @Test("What the library refuses of a device is an error")
    func refuses() async throws {
        let circuit = try Circuits.makeBellPair()
        let target = try makeRow()

        #expect(throws: AlqontrolError.self) { try Target(deviceConfig: "{") }
        await #expect(throws: AlqontrolError.self) {
            try await transpile(circuit, target: target, options: TranspileOptions(initialLayout: [0, 0]))
        }
    }

    @Test("Shots are counted under the keys of a simulation")
    func countsShots() throws {
        let counts = try getCountsOfShots(try Circuits.makeBellPair(), ["c[0]": [0, 1, 1], "c[1]": [0, 1, 0]])

        #expect(counts == ["00": 1, "01": 1, "11": 1])
    }

    @Test("A value that is no bit is refused by the name of the bit")
    func refusesValueThatIsNoBit() throws {
        let circuit = try Circuits.makeBellPair()

        let error = try #require(throws: AlqontrolError.self) {
            try getCountsOfShots(circuit, ["c[0]": [.nan], "c[1]": [0]])
        }

        #expect(error.message.contains("the bit 'c[0]' has the value NaN"))
    }

    /// Makes a device of three qubits in a row.
    private func makeRow() throws -> Target {
        try Target(numQubits: 3, couplingMap: [(0, 1), (1, 2)], basisGates: ["rx", "ry", "rz", "cz"])
    }
}
