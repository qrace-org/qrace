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
struct ArgumentTests {
    @Test("A number below 0 is refused by name, and changes nothing")
    func refusesNegativeNumbers() async throws {
        var circuit = try QuantumCircuit(2, 2)
        let program = circuit.toQASM()
        let state = try await getStatevector(try QuantumCircuit(1))

        try expectRefused("numQubits") { _ = try QuantumCircuit(-1) }
        try expectRefused("numClbits") { _ = try QuantumCircuit(1, -1) }
        try expectRefused("size") { try circuit.addQuantumRegister(size: -1, name: "a") }
        try expectRefused("size") { try circuit.addClassicalRegister(size: -1, name: "a") }
        try expectRefused("a qubit of 'h'") { try circuit.h(-1) }
        try expectRefused("a qubit of 'cx'") { try circuit.append("cx", qubits: [0, -1]) }
        try expectRefused("a qubit to measure") { try circuit.measure(-1, 0) }
        try expectRefused("a bit to measure into") { try circuit.measure([0], [-1]) }
        try expectRefused("a qubit to reset") { try circuit.reset(-1) }
        try expectRefused("a qubit of a barrier") { try circuit.barrier(0, -1) }
        try expectRefused("a qubit of a delay") { try circuit.delay(1, -1, unit: "ns") }
        try expectRefused("a qubit to compose on") { _ = try circuit.compose(circuit, qubits: [-1]) }
        try expectRefused("a bit to compose on") { _ = try circuit.compose(circuit, clbits: [-1]) }
        try expectRefused("numCtrlQubits") { _ = try circuit.control(-1) }
        try expectRefused("index") { _ = try state.amplitude(-1) }
        try expectRefused("numQubits") { _ = try Target(numQubits: -1, couplingMap: [], basisGates: []) }
        try expectRefused("a qubit of couplingMap") {
            _ = try Target(numQubits: 2, couplingMap: [(0, -1)], basisGates: [])
        }
        try expectRefused("numQubits") { _ = try qft(-1) }
        try expectRefused("numEvaluationQubits") { _ = try phaseEstimation(-1, circuit) }
        try expectRefused("numSolutions") { _ = try optimalNumIterations(numSolutions: -1, numQubits: 2) }
        try expectRefused("reps") { _ = try realAmplitudes(2, reps: -1) }
        try expectRefused("reps") { _ = try efficientSU2(2, reps: -1) }
        try expectRefused("numStateQubits") { _ = try adder(-1) }
        try expectRefused("numStateQubits") { _ = try multiplier(-1) }
        try expectRefused("the count of '0'") { _ = try drawHistogramSVG(["0": -1]) }
        #expect(circuit.toQASM() == program)
    }

    @Test(
        "An option of a simulation below 0 is refused by name",
        arguments: [("shots", SimulationOptions(shots: -1)), ("maxQubits", SimulationOptions(maxQubits: -1))])
    func refusesSimulationOptions(_ name: String, _ options: SimulationOptions) async throws {
        let circuit = try Circuits.makeBellPair()

        let error = try await #require(throws: AlqontrolError.self) { try await simulate(circuit, options: options) }

        #expect(error.message.hasPrefix("\(name) is -1"))
    }

    @Test(
        "An option of a fit out of range is refused by name",
        arguments: [
            ("optimizationLevel", TranspileOptions(optimizationLevel: -1)),
            ("optimizationLevel", TranspileOptions(optimizationLevel: 4)),
            ("optimizationLevel", TranspileOptions(optimizationLevel: 256)),
            ("a qubit of initialLayout", TranspileOptions(initialLayout: [0, -1])),
        ])
    func refusesTranspileOptions(_ name: String, _ options: TranspileOptions) async throws {
        let circuit = try Circuits.makeBellPair()
        let target = try Target(numQubits: 2, couplingMap: [(0, 1)], basisGates: ["cz"])

        let error = try await #require(throws: AlqontrolError.self) {
            try await transpile(circuit, target: target, options: options)
        }

        #expect(error.message.hasPrefix("\(name) is "))
    }

    @Test("A number too large for the library is refused, and not cut")
    func refusesLargeNumbers() throws {
        let circuit = try QuantumCircuit(1)

        try expectRefused("fold") { _ = try circuit.draw(fold: 1 << 32) }
        try expectRefused("fold") { _ = try circuit.drawSVG(fold: 1 << 32) }
        try expectRefused("fold") { _ = try circuit.drawLaTeX(fold: 1 << 32) }
        try expectRefused("exponent") { _ = try circuit.power(.min) }
        #expect(throws: AlqontrolError.self) { try QuantumCircuit(.max) }
        #expect(throws: AlqontrolError.self) { try circuit.draw(fold: -2) }
    }

    @Test("A text with a zero character in it is refused, and not read up to it")
    func refusesZeroCharacter() {
        #expect(throws: AlqontrolError.self) { try formatQASM("qubit q;\0 h q;") }
    }

    /// Checks that an argument is refused before the library is called, by a message that starts with its name.
    private func expectRefused(_ name: String, _ call: () throws -> Void) throws {
        let error = try #require(throws: AlqontrolError.self, performing: call)
        #expect(error.kind == .invalidInput)
        #expect(error.message.hasPrefix("\(name) is "), "\(error.message)")
    }
}
