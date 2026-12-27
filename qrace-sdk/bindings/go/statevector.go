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
	"fmt"
	"unsafe"

	layer "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/generated/alqontrol"
)

// maxListedQubits is the most qubits a state may have to be given as a key for each value: about a million.
const maxListedQubits = 20

// Statevector is the state of some qubits, which GetStatevector gives. Several goroutines may use it at the same time.
//
// It takes 16 bytes for each value the qubits can have, which Go's garbage collector does not see. Close gives them
// back at once. The zero value cannot be used.
type Statevector struct {
	handle *layer.Statevector
}

// Close frees the state, which cannot be used any more. One that is not closed is freed some time after nothing refers
// to it.
func (s *Statevector) Close() {
	s.handle.Close()
}

// NumQubits is how many qubits the state is of.
func (s *Statevector) NumQubits() (int, error) {
	return layer.StatevectorNumQubits(s.handle)
}

// Amplitudes gives the amplitude of each value of the qubits, at the index the value is as a number: bit q of the index
// is qubit q.
func (s *Statevector) Amplitudes() ([]complex128, error) {
	values, err := layer.StatevectorGetAmplitudes(s.handle)
	if err != nil {
		return nil, err
	}
	// Both are two numbers of 64 bits, and a state may fill too much of the memory to be copied once more.
	return unsafe.Slice((*complex128)(unsafe.Pointer(unsafe.SliceData(values))), len(values)), nil
}

// Amplitude gives one amplitude: the one at index of Amplitudes.
func (s *Statevector) Amplitude(index int) (complex128, error) {
	value, err := layer.StatevectorGetAmplitude(s.handle, index)
	return complex(value.Re, value.Im), err
}

// Probabilities gives how likely each value of the qubits is to be measured, at the index its amplitude has.
func (s *Statevector) Probabilities() ([]float64, error) {
	return layer.StatevectorGetProbabilities(s.handle)
}

// ProbabilitiesDict gives how likely each value of the qubits is to be measured, by the value as a key of counts writes
// it: qubit 0 last. A value that is never measured is left out. It is for a state of 20 qubits at most.
func (s *Statevector) ProbabilitiesDict() (map[string]float64, error) {
	numQubits, err := s.NumQubits()
	if err != nil {
		return nil, err
	}
	if numQubits > maxListedQubits {
		return nil, newError(Unsupported,
			"ProbabilitiesDict is for %d qubits at most, and the state has %d: use Probabilities",
			maxListedQubits, numQubits)
	}
	probabilities, err := s.Probabilities()
	if err != nil {
		return nil, err
	}
	likely := map[string]float64{}
	for index, probability := range probabilities {
		if probability > 0 {
			likely[fmt.Sprintf("%0*b", numQubits, index)] = probability
		}
	}
	return likely, nil
}

// ExpectationValue gives what the state is expected to measure of an observable: its mean over many shots.
func (s *Statevector) ExpectationValue(observable *SparsePauliOp) (float64, error) {
	return layer.StatevectorExpectationValue(s.handle, observable.handle)
}
