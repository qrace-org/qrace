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

package qrace_test

import (
	"math"
	"testing"

	qrace "github.com/qrace-org/qrace/qrace-sdk/bindings/go"
	. "github.com/qrace-org/qrace/qrace-sdk/bindings/go/internal/testutils"
)

func TestANumberBelowZeroIsRefusedByName(t *testing.T) {
	circuit := MakeBellPair()
	target := Must(qrace.NewTarget(2, [][2]int{{0, 1}}, []string{"cz"}))
	state := Must(qrace.GetStatevector(t.Context(), Must(qrace.NewQuantumCircuit(1, 0))))
	level := -1

	for name, call := range map[string]func() error{
		"num_qubits":            func() error { return getError(qrace.NewQuantumCircuit(-1, 0)) },
		"num_clbits":            func() error { return getError(qrace.NewQuantumCircuit(1, -1)) },
		"qubits":                func() error { return getError(circuit.Compose(circuit, []int{-1}, nil)) },
		"clbits":                func() error { return getError(circuit.Compose(circuit, nil, []int{-1})) },
		"num_ctrl_qubits":       func() error { return getError(circuit.Control(-1)) },
		"index":                 func() error { return getError(state.Amplitude(-1)) },
		"qubit2":                func() error { return getError(qrace.NewTarget(2, [][2]int{{0, -1}}, nil)) },
		"num_evaluation_qubits": func() error { return getError(qrace.PhaseEstimation(-1, circuit)) },
		"numSolutions":          func() error { return getError(qrace.OptimalNumIterations(-1, 2)) },
		"reps":                  func() error { return getError(qrace.RealAmplitudes(2, 0, -1)) },
		"num_state_qubits":      func() error { return getError(qrace.Adder(-1)) },
		"11":                    func() error { return getError(qrace.DrawHistogramSVG(map[string]int{"11": -1}, nil)) },
		"Shots": func() error {
			return getError(qrace.Simulate(t.Context(), circuit, &qrace.SimulationOptions{Shots: -1}))
		},
		"max_qubits": func() error {
			return getError(qrace.Simulate(t.Context(), circuit, &qrace.SimulationOptions{MaxQubits: -1}))
		},
		"OptimizationLevel": func() error {
			options := &qrace.TranspileOptions{OptimizationLevel: &level}
			return getError(qrace.Transpile(t.Context(), circuit, target, options))
		},
	} {
		t.Run(name, func(t *testing.T) {
			RequireRefused(t, call(), qrace.InvalidInput, "'"+name+"' is -1")
		})
	}
}

func TestANumberTooLargeForTheLibraryIsRefusedAndNotCut(t *testing.T) {
	const tooLarge = 1 << 32
	circuit := MakeBellPair()
	target := Must(qrace.NewTarget(2, [][2]int{{0, 1}}, []string{"cz"}))
	level := 256 + 1

	for name, err := range map[string]error{
		"text":     getError(circuit.Draw(&qrace.DrawOptions{Fold: tooLarge + 80})),
		"svg":      getError(circuit.DrawSVG(&qrace.SVGOptions{Fold: tooLarge + 80})),
		"latex":    getError(circuit.DrawLaTeX(&qrace.LaTeXOptions{Fold: tooLarge + 80})),
		"exponent": getError(circuit.Power(math.MinInt)),
		"level": getError(qrace.Transpile(
			t.Context(), circuit, target, &qrace.TranspileOptions{OptimizationLevel: &level})),
	} {
		t.Run(name, func(t *testing.T) {
			RequireRefused(t, err, qrace.InvalidInput, "which is out of its range")
		})
	}
}

func TestAValueThatIsNoneOfAnEnumIsRefused(t *testing.T) {
	_, err := qrace.RealAmplitudes(2, 4, 1)
	RequireRefused(t, err, qrace.InvalidInput, "'entanglement' is 4")

	_, err = MakeBellPair().DrawSVG(&qrace.SVGOptions{Theme: -1})
	RequireRefused(t, err, qrace.InvalidInput, "'theme' is -1")
}

func TestATextWithAZeroByteIsRefusedAndNotReadUpToIt(t *testing.T) {
	_, err := qrace.FormatQASM("qubit q;\x00 h q;")
	RequireRefused(t, err, qrace.InvalidInput, "'qasm' has a zero byte in it")
}

func getError[Value any](_ Value, err error) error {
	return err
}
