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
//

package alqontrol

import (
	layer "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/generated/alqontrol"
)

// PauliTerm is a Pauli string of an observable, and the number it is multiplied by.
type PauliTerm struct {
	Label       string
	Coefficient float64
}

// SparsePauliOp is a sum of Pauli strings, each times a number: what is asked of a state or of counts. Several
// goroutines may use it at the same time. The zero value cannot be used: NewSparsePauliOp makes one.
type SparsePauliOp struct {
	handle *layer.SparsePauliOp
}

// NewSparsePauliOp makes the sum of Pauli strings, each multiplied by the number at its place in the other list. A
// string has a letter a qubit, I, X, Y or Z, and qubit 0 is the last.
func NewSparsePauliOp(labels []string, coefficients []float64) (*SparsePauliOp, error) {
	handle, err := layer.SparsePauliOpFromList(labels, coefficients)
	if err != nil {
		return nil, err
	}
	return &SparsePauliOp{handle}, nil
}

// NumQubits is how many qubits the observable is on.
func (o *SparsePauliOp) NumQubits() int {
	return must(layer.SparsePauliOpNumQubits(o.handle))
}

// ToList lists the Pauli strings with their numbers.
func (o *SparsePauliOp) ToList() []PauliTerm {
	terms := make([]PauliTerm, must(layer.SparsePauliOpGetTermCount(o.handle)))
	for index := range terms {
		term := must(layer.SparsePauliOpGetTerm(o.handle, index))
		terms[index] = PauliTerm{Label: *term.Label, Coefficient: term.Coefficient}
	}
	return terms
}
