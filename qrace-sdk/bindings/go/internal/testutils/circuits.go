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
//

// Package testutils has what the tests share.
package testutils

import qrace "github.com/qrace-org/qrace/qrace-sdk/bindings/go"

// MakeBellPair makes a circuit whose two qubits are measured alike.
func MakeBellPair() *qrace.QuantumCircuit {
	circuit := Must(qrace.NewQuantumCircuit(2, 2))
	circuit.H(0)
	circuit.CX(0, 1)
	circuit.Measure([]int{0, 1}, []int{0, 1})
	return circuit
}

// MakeLayers makes a circuit that takes as long to simulate as it has layers.
func MakeLayers(numQubits, numLayers int) *qrace.QuantumCircuit {
	circuit := Must(qrace.NewQuantumCircuit(numQubits, 0))
	for range numLayers {
		for qubit := range numQubits {
			circuit.H(qubit)
			circuit.T(qubit)
		}
	}
	return circuit
}
