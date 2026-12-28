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
	"strings"
	"testing"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
	. "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/testutils"
)

func TestTheFourierTransformOf0HasEveryValueAlike(t *testing.T) {
	expected := map[string]float64{"00": 0.25, "01": 0.25, "10": 0.25, "11": 0.25}
	requireProbabilities(t, Must(alqontrol.QFT(2)), expected)
}

func TestAPhaseIsEstimated(t *testing.T) {
	turn := Must(alqontrol.NewQuantumCircuit(1, 0))
	turn.P(3.0/8*2*math.Pi, 0)
	start := Must(alqontrol.NewQuantumCircuit(4, 0))
	start.X(3)

	estimation := Must(alqontrol.PhaseEstimation(3, turn))

	requireProbabilities(t, Must(start.Compose(estimation, nil, nil)), map[string]float64{"1011": 1})
}

func TestASearchFindsTheValueThatIsMarkedFromEitherStart(t *testing.T) {
	start := Must(alqontrol.NewQuantumCircuit(2, 0))
	start.H(0)
	start.H(1)
	oracle := Must(alqontrol.GroverOracle([]string{"10"}))

	RequireEqual(t, Must(alqontrol.OptimalNumIterations(1, 2)), 1)
	for _, statePreparation := range []*alqontrol.QuantumCircuit{nil, start} {
		step := Must(alqontrol.GroverOperator(oracle, statePreparation))
		requireProbabilities(t, Must(start.Compose(step, nil, nil)), map[string]float64{"10": 1})
	}
}

func TestAnEntanglementSaysWhichQubitsALayerTies(t *testing.T) {
	for _, test := range []struct {
		entanglement alqontrol.Entanglement
		first        string
		count        int
	}{
		{alqontrol.EntanglementReverseLinear, "cx q[2], q[3];", 3},
		{alqontrol.EntanglementLinear, "cx q[0], q[1];", 3},
		{alqontrol.EntanglementCircular, "cx q[3], q[0];", 4},
		{alqontrol.EntanglementFull, "cx q[0], q[1];", 6},
	} {
		program := Must(Must(alqontrol.RealAmplitudes(4, test.entanglement, 1)).ToQASM())

		_, ties, _ := strings.Cut(program, "\ncx ")
		first, _, _ := strings.Cut("cx "+ties, "\n")
		RequireEqual(t, first, test.first)
		RequireEqual(t, strings.Count(program, "\ncx "), test.count)
	}
}

func TestACostBecomesAnAnsatz(t *testing.T) {
	cost := Must(alqontrol.NewSparsePauliOp([]string{"IZZ", "ZZI"}, []float64{1, 1}))

	ansatz := Must(alqontrol.QAOAAnsatz(cost, 2))

	RequireEqual(t, ansatz.Parameters(), []string{"beta_0", "beta_1", "gamma_0", "gamma_1"})
}

func TestNumbersAreAddedAndMultiplied(t *testing.T) {
	// a is 3, on qubits 0 and 1, and b is 2, on qubits 2 and 3.
	numbers := Must(alqontrol.NewQuantumCircuit(4, 0))
	numbers.X(0)
	numbers.X(1)
	numbers.X(3)

	for _, test := range []struct {
		calculation *alqontrol.QuantumCircuit
		expected    string
	}{
		{Must(alqontrol.Adder(2)), "010111"},
		{Must(alqontrol.Multiplier(2)), "001101011"},
	} {
		start := Must(alqontrol.NewQuantumCircuit(test.calculation.NumQubits(), 0))
		start = Must(start.Compose(numbers, nil, nil))
		requireProbabilities(t, Must(start.Compose(test.calculation, nil, nil)), map[string]float64{test.expected: 1})
	}
}

func TestAStateIsPreparedAndOneThatACircuitLeftIsPreparedAgain(t *testing.T) {
	state := Must(alqontrol.GetStatevector(t.Context(), Must(alqontrol.PrepareState([]complex128{0.6, 0.8i}))))

	again := Must(alqontrol.PrepareState(Must(state.Amplitudes())))

	requireProbabilities(t, again, map[string]float64{"0": 0.36, "1": 0.64})
}

func TestWhatCannotBePartOfAReadyMadeCircuitIsRefused(t *testing.T) {
	_, err := alqontrol.PhaseEstimation(1, MakeBellPair())
	RequireRefused(t, err, alqontrol.InvalidInput, "")
	_, err = alqontrol.GroverOracle([]string{"0", "00"})
	RequireRefused(t, err, alqontrol.InvalidInput, "")
	_, err = alqontrol.Adder(10_001)
	RequireRefused(t, err, alqontrol.Unsupported, "")
}

// requireProbabilities checks how likely each value of the qubits is, where the expected ones add up to 1.
func requireProbabilities(t *testing.T, circuit *alqontrol.QuantumCircuit, expected map[string]float64) {
	t.Helper()
	state := Must(alqontrol.GetStatevector(t.Context(), circuit))
	probabilities := Must(state.ProbabilitiesDict())
	for bits, probability := range expected {
		if !IsNear(probabilities[bits], probability) {
			t.Fatalf("they are %v, and not %v", probabilities, expected)
		}
	}
}
