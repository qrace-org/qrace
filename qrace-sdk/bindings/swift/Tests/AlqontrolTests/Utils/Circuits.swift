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

/// Circuits that several tests use.
enum Circuits {
    /// Two qubits that are always measured alike.
    static func makeBellPair() throws -> QuantumCircuit {
        var circuit = try QuantumCircuit(2, 2)
        try circuit.h(0)
        try circuit.cx(0, 1)
        try circuit.measure([0, 1], [0, 1])
        return circuit
    }

    /// Layers of an `h` and a `t` on each qubit: a circuit whose state takes long to work out.
    static func makeLayers(_ numQubits: Int, _ numLayers: Int) throws -> QuantumCircuit {
        var circuit = try QuantumCircuit(numQubits)
        for _ in 0..<numLayers {
            for qubit in 0..<numQubits {
                try circuit.h(qubit)
                try circuit.t(qubit)
            }
        }
        return circuit
    }
}
