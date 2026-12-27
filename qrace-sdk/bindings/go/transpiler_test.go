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

package alqontrol_test

import (
	"math"
	"testing"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
	. "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/testutils"
)

func TestAFittedCircuitHasTheGatesOfTheTargetOnly(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(3, 0))
	circuit.H(0)
	circuit.CX(0, 1)
	circuit.CX(0, 2)
	shouldReset := false

	options := &alqontrol.TranspileOptions{ShouldResetQubits: &shouldReset}
	fitted := Must(alqontrol.Transpile(t.Context(), circuit, makeRow(), options))

	operations := Must(fitted.Circuit.CountOps())
	for _, gate := range []string{"rx", "ry", "rz", "cz"} {
		delete(operations, gate)
	}
	RequireEqual(t, operations, map[string]int{})
	state := Must(alqontrol.GetStatevector(t.Context(), fitted.Circuit))
	probabilities := Must(state.Probabilities())
	RequireEqual(t, IsNear(probabilities[0], 0.5) && IsNear(probabilities[7], 0.5), true)
}

func TestACircuitIsFittedFromTheQubitsItIsToldAndResetUnlessToldOtherwise(t *testing.T) {
	level := 0
	options := &alqontrol.TranspileOptions{OptimizationLevel: &level, InitialLayout: []int{2, 1}}

	fitted := Must(alqontrol.Transpile(t.Context(), MakeBellPair(), makeRow(), options))

	RequireEqual(t, fitted.InitialLayout, []int{2, 1})
	RequireEqual(t, Must(fitted.Circuit.CountOps())["reset"], 2)
}

func TestATargetGivesItsQubitsAndCouplings(t *testing.T) {
	RequireEqual(t, makeRow().Qubits(), []int{0, 1, 2})
	RequireEqual(t, makeRow().CouplingMap(), [][2]int{{0, 1}, {1, 2}})
}

func TestWhatTheLibraryRefusesOfADeviceIsAnError(t *testing.T) {
	_, err := alqontrol.TargetFromDeviceConfig("{")
	RequireRefused(t, err, alqontrol.InvalidInput, "")

	options := &alqontrol.TranspileOptions{InitialLayout: []int{0, 0}}
	_, err = alqontrol.Transpile(t.Context(), MakeBellPair(), makeRow(), options)
	RequireRefused(t, err, alqontrol.InvalidInput, "")
}

func TestShotsAreCountedUnderTheKeysOfASimulation(t *testing.T) {
	measured := map[string][]float64{"c[0]": {0, 1, 1}, "c[1]": {0, 1, 0}}

	counts := Must(alqontrol.GetCountsOfShots(MakeBellPair(), measured))

	RequireEqual(t, counts, map[string]int{"00": 1, "01": 1, "11": 1})
	measured["c[0]"][0] = math.NaN()
	_, err := alqontrol.GetCountsOfShots(MakeBellPair(), measured)
	RequireRefused(t, err, alqontrol.InvalidInput, "the bit 'c[0]' has the value NaN")
}

// makeRow makes a device of three qubits in a row.
func makeRow() *alqontrol.Target {
	return Must(alqontrol.NewTarget(3, [][2]int{{0, 1}, {1, 2}}, []string{"rx", "ry", "rz", "cz"}))
}
