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
struct AlgorithmTests {
    @Test("The Fourier transform of 0 has every value alike")
    func transforms() async throws {
        try await expectProbabilities(["00": 0.25, "01": 0.25, "10": 0.25, "11": 0.25], try qft(2))
    }

    @Test("A phase is estimated")
    func estimatesPhase() async throws {
        var turn = try QuantumCircuit(1)
        try turn.p(3.0 / 8 * 2 * .pi, 0)
        var start = try QuantumCircuit(4)
        try start.x(3)

        try await expectProbabilities(["1011": 1], try start.compose(try phaseEstimation(3, turn)))
    }

    @Test("A search finds the value that is marked, from either start")
    func searches() async throws {
        var start = try QuantumCircuit(2)
        try start.h(0)
        try start.h(1)
        let oracle = try groverOracle(["10"])

        #expect(try optimalNumIterations(numSolutions: 1, numQubits: 2) == 1)
        try await expectProbabilities(["10": 1], try start.compose(try groverOperator(oracle)))
        try await expectProbabilities(
            ["10": 1], try start.compose(try groverOperator(oracle, statePreparation: start)))
    }

    @Test("An ansatz has 3 layers and reverse linear ties unless told otherwise")
    func makesAnsatz() throws {
        let real = try realAmplitudes(3)
        let complex = try efficientSU2(3)

        #expect(try real.toQASM() == realAmplitudes(3, entanglement: .reverseLinear, reps: 3).toQASM())
        #expect(real.parameters.count == 12)
        #expect(try complex.toQASM() == efficientSU2(3, entanglement: .reverseLinear, reps: 3).toQASM())
        #expect(complex.parameters.count == 24)
    }

    @Test(
        "An entanglement says which qubits a layer ties",
        arguments: [
            (Entanglement.reverseLinear, "cx q[2], q[3];", 3),
            (Entanglement.linear, "cx q[0], q[1];", 3),
            (Entanglement.circular, "cx q[3], q[0];", 4),
            (Entanglement.full, "cx q[0], q[1];", 6),
        ])
    func tiesQubits(_ entanglement: Entanglement, _ first: String, _ count: Int) throws {
        let program = try realAmplitudes(4, entanglement: entanglement, reps: 1).toQASM()

        let ties = program.split(separator: "\n").filter { $0.hasPrefix("cx ") }
        #expect(ties.count == count)
        #expect(ties.first.map(String.init) == first)
    }

    @Test("A cost becomes an ansatz of one layer unless told otherwise")
    func makesAnsatzOfCost() throws {
        let cost = try SparsePauliOp([("IZZ", 1), ("ZZI", 1)])

        #expect(try qaoaAnsatz(cost).parameters == ["beta_0", "gamma_0"])
        #expect(try qaoaAnsatz(cost, reps: 2).parameters == ["beta_0", "beta_1", "gamma_0", "gamma_1"])
    }

    @Test("Numbers are added and multiplied")
    func calculates() async throws {
        // a is 3, on qubits 0 and 1, and b is 2, on qubits 2 and 3.
        var numbers = try QuantumCircuit(4)
        try numbers.x(0)
        try numbers.x(1)
        try numbers.x(3)

        let sum = try QuantumCircuit(6).compose(numbers).compose(try adder(2))
        let product = try QuantumCircuit(9).compose(numbers).compose(try multiplier(2))

        try await expectProbabilities(["010111": 1], sum)
        try await expectProbabilities(["001101011": 1], product)
    }

    @Test("A state is prepared, and one that a circuit left is prepared again")
    func preparesState() async throws {
        let state = try await getStatevector(try prepareState([Complex(0.6), Complex(0, 0.8)]))

        let amplitudes = try await getStatevector(try prepareState(state.amplitudes())).amplitudes()

        #expect(amplitudes.count == 2)
        #expect(abs(amplitudes[0].real - 0.6) <= 1e-9)
        #expect(abs(amplitudes[1].imaginary - 0.8) <= 1e-9)
    }

    @Test("What cannot be part of a ready-made circuit is refused")
    func refuses() throws {
        var measured = try QuantumCircuit(1)
        try measured.measureAll()

        #expect(try #require(throws: AlqontrolError.self) { try phaseEstimation(1, measured) }.kind == .invalidInput)
        #expect(try #require(throws: AlqontrolError.self) { try groverOracle(["0", "00"]) }.kind == .invalidInput)
        #expect(
            try #require(throws: AlqontrolError.self) { try prepareState([Complex(1), Complex(1)]) }.kind
                == .invalidInput)
        #expect(try #require(throws: AlqontrolError.self) { try adder(10_001) }.kind == .unsupported)
    }

    /// Checks how likely each value of the qubits of a circuit is, where every value that is not named never is.
    private func expectProbabilities(_ expected: [String: Double], _ circuit: QuantumCircuit) async throws {
        let probabilities = try await getStatevector(circuit).probabilitiesDict()
        for (bits, probability) in expected {
            #expect(abs(probabilities[bits, default: 0] - probability) <= 1e-9, "\(probabilities)")
        }
        #expect(abs(expected.values.reduce(0, +) - 1) <= 1e-9)
    }
}
