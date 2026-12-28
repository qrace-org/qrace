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

@Suite(.longCallLimit)
struct SimulationTests {
    @Test("A Bell pair is measured alike, and a seed gives the same counts again")
    func countsBellPair() async throws {
        let circuit = try Circuits.makeBellPair()

        let result = try await simulate(circuit, options: SimulationOptions(shots: 1000))
        let again = try await simulate(circuit, options: SimulationOptions(shots: 1000, seed: result.seed))

        let counts = result.getCounts()
        #expect(counts.keys.sorted() == ["00", "11"])
        #expect(counts.values.reduce(0, +) == 1000)
        #expect(result.shots == 1000)
        #expect(again == result)
    }

    @Test("Any seed there is can be given, and there are 1024 shots unless told otherwise")
    func takesAnySeed() async throws {
        let result = try await simulate(try Circuits.makeBellPair(), options: SimulationOptions(seed: .max))

        #expect(result.seed == .max)
        #expect(result.shots == 1024)
    }

    @Test("Noise is in what is counted")
    func addsNoise() async throws {
        var circuit = try QuantumCircuit(1, 1)
        try circuit.measure(0, 0)
        let options = SimulationOptions(shots: 100, noise: NoiseModel(readout0As1: 1))

        #expect(try await simulate(circuit, options: options).getCounts() == ["1": 100])
    }

    @Test("What a simulation refuses is an error that says why")
    func refusesOptions() async throws {
        var circuit = try QuantumCircuit(2, 2)
        try circuit.t(0)
        try circuit.t(1)
        try circuit.measure([0, 1], [0, 1])
        let noTimes = Relaxation(t1: 0, t2: 0, gateSeconds: 0)

        try await expectRefused(circuit, SimulationOptions(shots: 0), .invalidInput, "needs 1 shot or more")
        try await expectRefused(
            circuit, SimulationOptions(noise: NoiseModel(bitFlip: 2)), .invalidInput, "from 0 to 1, and not 2")
        try await expectRefused(
            circuit, SimulationOptions(noise: NoiseModel(relaxation: noTimes)), .invalidInput, "above 0 seconds")
        try await expectRefused(circuit, SimulationOptions(maxQubits: 1), .unsupported, "qubits")
    }

    @Test("A state gives its amplitudes and probabilities")
    func readsState() async throws {
        var circuit = try QuantumCircuit(2)
        try circuit.x(0)

        let state = try await getStatevector(circuit)

        #expect(state.numQubits == 2)
        #expect(state.amplitudes() == [Complex(0), Complex(1), Complex(0), Complex(0)])
        #expect(try state.amplitude(1) == Complex(1))
        #expect(state.probabilities() == [0, 1, 0, 0])
        #expect(try state.probabilitiesDict() == ["01": 1])
        let error = try #require(throws: AlqontrolError.self) { try state.amplitude(4) }
        #expect(error.message.contains("there is no amplitude 4: the state has 4"))
    }

    @Test("A state goes on from a label and is measured")
    func measuresState() async throws {
        var circuit = try QuantumCircuit(2)
        try circuit.cx(1, 0)
        let bell = try await Statevector(label: "+0").evolve(circuit)

        let counts = try await bell.sampleCounts(shots: 1000, seed: 7)
        let (value, after) = try await bell.measure([1], seed: 3)

        #expect(counts.keys.sorted() == ["00", "11"])
        #expect(counts.values.reduce(0, +) == 1000)
        #expect(try await bell.sampleCounts(shots: 1000, seed: 7) == counts)
        #expect(try Array(after.probabilitiesDict().keys) == [value + value])
        #expect(try await after.measure().value == value + value)
        #expect(try bell.probabilitiesDict().count == 2)
        let error = try #require(throws: AlqontrolError.self) { try Statevector(label: "0x") }
        #expect(error.message.contains("'0x' has 'x'"))
    }

    @Test("A state of many qubits gives numbers, and refuses a text for each value")
    func readsLargeState() async throws {
        var circuit = try QuantumCircuit(21)
        try circuit.x(20)

        let state = try await getStatevector(circuit)

        #expect(state.probabilities().count == 1 << 21)
        #expect(state.amplitudes()[1 << 20] == Complex(1))
        let error = try #require(throws: AlqontrolError.self) { try state.probabilitiesDict() }
        #expect(error.kind == .unsupported)
        #expect(error.message.contains("for 20 qubits at most, and the state has 21: use probabilities()"))
    }

    @Test("An observable is asked of a state and of counts")
    func asksObservables() async throws {
        var circuit = try QuantumCircuit(2)
        try circuit.h(0)
        try circuit.cx(0, 1)
        let observable = try SparsePauliOp([("ZZ", 1), ("XX", 0.5)])
        let parity = try SparsePauliOp([("ZZ", 1)])

        #expect(observable.numQubits == 2)
        #expect(observable.toList().map(\.0) == ["ZZ", "XX"])
        #expect(observable.toList().map(\.1) == [1, 0.5])
        let expected = try await getStatevector(circuit).expectationValue(observable)
        #expect(isNear(expected, 1.5))
        #expect(isNear(try getExpectationValueOfCounts(["00": 60, "01": 10, "11": 30], parity), 0.8))
    }

    @Test("A circuit of 500 qubits has an expectation value though no state")
    func asksCliffordCircuit() async throws {
        var circuit = try QuantumCircuit(500)
        try circuit.h(0)
        for qubit in 0..<499 {
            try circuit.cx(qubit, qubit + 1)
        }
        let observable = try SparsePauliOp([(String(repeating: "X", count: 500), 1)])

        let expected = try await getExpectationValue(circuit, observable)

        #expect(isNear(expected, 1))
        await #expect(throws: AlqontrolError.self) { try await getStatevector(circuit) }
    }

    @Test("Some gates and qubits have noise of their own")
    func hasLocalNoise() async throws {
        var circuit = try QuantumCircuit(2)
        try circuit.x(0)
        try circuit.x(1)
        try circuit.cx(0, 1)
        try circuit.measureAll()
        let flip = LocalNoise(NoiseModel(bitFlip: 1), gate: "x", qubits: [0])
        let pair = LocalNoise(NoiseModel(depolarizingPair: 1), qubits: [1, 0])

        let flipped = try await simulate(
            circuit, options: SimulationOptions(shots: 100, noise: NoiseModel(local: [flip])))
        let mixed = try await simulate(
            circuit, options: SimulationOptions(shots: 100, noise: NoiseModel(local: [flip, pair])))

        #expect(flipped.getCounts() == ["10": 100])
        #expect(mixed.getCounts().count == 4)
    }

    @Test("An observable is estimated on noisy qubits")
    func estimatesOnNoisyQubits() async throws {
        var circuit = try QuantumCircuit(1)
        try circuit.h(0)
        let options = SimulationOptions(shots: 10, noise: NoiseModel(phaseFlip: 1))

        let value = try await estimateExpectationValue(circuit, try SparsePauliOp([("X", 1)]), options: options)

        #expect(isNear(value, -1))
    }

    @Test("A gradient has a number a parameter, in the order of the circuit")
    func givesGradient() async throws {
        // Its state is expected to measure cos(a) * cos(b) of ZZ.
        let program = "input float a; input float b; qubit[2] q; rx(a) q[0]; ry(b) q[1];"
        let circuit = try QuantumCircuit(qasm: program)
        let energy = try SparsePauliOp([("ZZ", 2)])

        let gradient = try await getGradient(circuit, ["b": 0.3, "a": 0.7], energy)

        #expect(gradient.count == 2)
        #expect(isNear(gradient[0], -2 * sin(0.7) * cos(0.3)))
        #expect(isNear(gradient[1], -2 * cos(0.7) * sin(0.3)))
        await #expect(throws: AlqontrolError.self) { try await getGradient(circuit, ["a": 0.7], energy) }
    }

    private func isNear(_ number: Double, _ expected: Double) -> Bool {
        abs(number - expected) <= 1e-9
    }

    private func expectRefused(
        _ circuit: QuantumCircuit,
        _ options: SimulationOptions,
        _ kind: AlqontrolError.Kind,
        _ message: String
    ) async throws {
        let error = try await #require(throws: AlqontrolError.self) { try await simulate(circuit, options: options) }
        #expect(error.kind == kind)
        #expect(error.message.contains(message), "\(error.message)")
    }
}
