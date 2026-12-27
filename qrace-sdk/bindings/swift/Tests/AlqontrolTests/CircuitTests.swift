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
struct CircuitTests {
    @Test("A circuit has as many qubits and bits as it is given, and none if it is given no number")
    func hasQubitsAndBits() throws {
        let circuit = try QuantumCircuit(3, 2)
        let empty = try QuantumCircuit()

        #expect(circuit.qregs == [Register(name: "q", size: 3)])
        #expect(circuit.cregs == [Register(name: "c", size: 2)])
        #expect(circuit.numQubits == 3)
        #expect(circuit.numClbits == 2)
        #expect(empty.numQubits + empty.numClbits == 0)
    }

    @Test("A circuit is read from a file")
    func readsFile() throws {
        let circuit = try QuantumCircuit(contentsOfFile: Repository.getPath("examples/bell.qasm"))

        #expect(try circuit.countOps() == Circuits.makeBellPair().countOps())
    }

    @Test("A file that is none, or a folder, is refused", arguments: ["examples/none.qasm", "examples"])
    func refusesMissingFile(_ file: String) {
        #expect(throws: AlqontrolError.self) { try QuantumCircuit(contentsOfFile: Repository.getPath(file)) }
    }

    @Test("A mistake in a program is an error with where it is")
    func locatesMistakes() throws {
        let error = try #require(throws: AlqontrolError.self) { try QuantumCircuit(qasm: "qubit q;\n\n  ¤") }

        #expect(error.kind == .invalidInput)
        #expect(error.line == 3)
        #expect(error.column == 3)
        #expect(error.message.contains("unexpected character '¤'"))
        #expect(error.localizedDescription == error.message)
    }

    @Test("A list of qubits is measured into a list of as many bits, or not at all")
    func measuresLists() throws {
        var circuit = try QuantumCircuit(3, 3)
        try circuit.measure(0..<2, [1, 0])
        try circuit.measure(2, 2)

        #expect(throws: AlqontrolError.self) { try circuit.measure([0, 1], [0]) }
        #expect(throws: AlqontrolError.self) { try circuit.measure([0, 7], [0, 1]) }

        #expect(circuit.toQASM().hasSuffix("c[1] = measure q[0];\nc[0] = measure q[1];\nc[2] = measure q[2];\n"))
    }

    @Test("No qubits are every qubit to a barrier and to a delay")
    func takesNoQubitsForAll() throws {
        var circuit = try QuantumCircuit(2)
        try circuit.barrier()
        try circuit.barrier(0, 1)
        try circuit.delay(1, [], unit: "ns")
        try circuit.delay(2, 1, unit: "us")

        #expect(circuit.toQASM().hasSuffix("barrier;\nbarrier q[0], q[1];\ndelay[1ns];\ndelay[2us] q[1];\n"))
    }

    @Test("A circuit lists what it does")
    func listsInstructions() throws {
        let circuit = try QuantumCircuit(
            qasm: #"include "stdgates.inc"; qubit[2] q; bit[2] c; bit d; negctrl @ rx(0.5) q[1], q[0];"#
                + " c = measure q; d = measure q[0];"
                + " if (c == 2) { x q[1]; if (d) { delay[2s] q[0]; } } else { h q[0]; }")

        let instructions = try circuit.instructions()

        #expect(instructions.map(\.name) == ["crx_o0", "measure", "measure", "measure", "if_else"])
        let (crx, measurement, branch) = (instructions[0], instructions[2], instructions[4])
        #expect(crx.params == [0.5] && crx.qubits == [1, 0] && crx.condition == nil)
        #expect(measurement.qubits == [1] && measurement.clbits == [1])
        #expect(branch.condition?.clbits == [0, 1] && branch.condition?.values == [2])
        #expect(branch.ifBlock.map(\.name) == ["x", "if_else"] && branch.elseBlock.map(\.name) == ["h"])
        let inner = branch.ifBlock[1]
        #expect(inner.condition?.clbits == [2] && inner.condition?.values == [1])
        #expect(inner.ifBlock.map(\.params) == [[2]])
    }

    @Test("A name in an angle is a new parameter of the circuit")
    func addsParameters() throws {
        var circuit = try QuantumCircuit(1)

        try circuit.rx("2 * theta", 0)
        try circuit.append("U", expressions: ["theta", "0.5", "phi"], qubits: [0])

        #expect(circuit.parameters == ["theta", "phi"])
        #expect(circuit.toQASM().contains("rx(2 * theta) q[0];\nU(theta, 0.5, phi) q[0];"))
    }

    @Test("A parameter is given a value in a new circuit")
    func assignsParameters() throws {
        let program = "input float theta; input float phi; qubit q; rx(theta) q; rz(phi) q;"
        let circuit = try QuantumCircuit(qasm: program)

        let assigned = try circuit.assignParameters(["phi": 0.5])

        #expect(assigned.parameters == ["theta"])
        #expect(circuit.parameters == ["theta", "phi"])
        let error = try #require(throws: AlqontrolError.self) { try circuit.assignParameters(["lam": 1]) }
        #expect(error.message.contains("no input named 'lam'"))
    }

    @Test("A copy is apart from its circuit, whichever of the two is changed")
    func keepsCopiesApart() throws {
        var circuit = try Circuits.makeBellPair()
        let program = circuit.toQASM()
        let kept = circuit
        var changed = circuit

        try changed.x(1)
        try circuit.measureAll()

        #expect(kept.toQASM() == program)
        #expect(changed.toQASM() == program + "x q[1];\n")
        #expect(circuit.numClbits == 4)
        #expect(changed.numClbits == 2)
    }

    @Test("A circuit made of others leaves them as they are")
    func composesCircuits() throws {
        var circuit = try QuantumCircuit(3)
        try circuit.h(0)
        var flip = try QuantumCircuit(1)
        try flip.x(0)

        let composed = try circuit.compose(try flip.control(), qubits: [2, 0]).compose(flip, qubits: 1...1)

        #expect(composed.toQASM().hasSuffix("h q[0];\ncx q[2], q[0];\nx q[1];\n"))
        #expect(try circuit.compose(circuit).size() == 2)
        #expect(try circuit.size() == 1)
        #expect(flip.numQubits == 1)
    }

    @Test("A program is formatted, and one of OpenQASM 2 converted")
    func writesPrograms() throws {
        let program = "OPENQASM 2.0;\ninclude \"qelib1.inc\";"

        #expect(try formatQASM("qubit   q;h    q;") == "qubit q;\nh q;\n")
        #expect(try convertQASM2(program) == "OPENQASM 3.0;\ninclude \"stdgates.inc\";")
    }

    @Test("A program as deep as is read is read and run on the small stack of a task")
    func readsDeepPrograms() async throws {
        let depth = 30
        let start = String(repeating: "if (true) {", count: depth)
        let program = "qubit q; bit c; \(start) U(pi, 0, pi) q; \(String(repeating: "}", count: depth)) c = measure q;"

        let circuit = try QuantumCircuit(qasm: program)

        #expect(try circuit.draw().isEmpty == false)
        #expect(try await simulate(circuit).getCounts() == ["1": 1024])
    }
}
