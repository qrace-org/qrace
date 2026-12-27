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

func TestABellPairIsMeasuredAlikeAndASeedGivesTheSameCountsAgain(t *testing.T) {
	circuit := MakeBellPair()

	result := Must(alqontrol.Simulate(t.Context(), circuit, &alqontrol.SimulationOptions{Shots: 1000}))
	options := &alqontrol.SimulationOptions{Shots: 1000, Seed: &result.Seed}
	again := Must(alqontrol.Simulate(t.Context(), circuit, options))

	counts := result.GetCounts()
	RequireEqual(t, len(counts), 2)
	RequireEqual(t, counts["00"]+counts["11"], 1000)
	RequireEqual(t, again, result)
}

func TestAnySeedCanBeGivenAndThereAre1024ShotsUnlessToldOtherwise(t *testing.T) {
	for _, seed := range []uint64{0, math.MaxUint64} {
		options := &alqontrol.SimulationOptions{Seed: &seed}

		result := Must(alqontrol.Simulate(t.Context(), MakeBellPair(), options))

		RequireEqual(t, result.Seed, seed)
		RequireEqual(t, result.Shots, 1024)
	}
}

func TestCountsThatAreChangedAreACopy(t *testing.T) {
	result := Must(alqontrol.Simulate(t.Context(), MakeBellPair(), nil))

	result.GetCounts()["01"] = 1

	RequireEqual(t, len(result.GetCounts()), 2)
}

func TestWhatASimulationRefusesIsAnErrorThatSaysWhy(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(2, 2))
	circuit.T(0)
	circuit.T(1)
	circuit.Measure([]int{0, 1}, []int{0, 1})
	flip := &alqontrol.NoiseModel{BitFlip: 2}
	noTimes := &alqontrol.NoiseModel{Relaxation: &alqontrol.Relaxation{}}

	_, err := alqontrol.Simulate(t.Context(), circuit, &alqontrol.SimulationOptions{Noise: flip})
	RequireRefused(t, err, alqontrol.InvalidInput, "from 0 to 1, and not 2")
	_, err = alqontrol.Simulate(t.Context(), circuit, &alqontrol.SimulationOptions{Noise: noTimes})
	RequireRefused(t, err, alqontrol.InvalidInput, "above 0 seconds")
	_, err = alqontrol.Simulate(t.Context(), circuit, &alqontrol.SimulationOptions{MaxQubits: 1})
	RequireRefused(t, err, alqontrol.Unsupported, "qubits")
}

func TestAStateGivesItsAmplitudesAndProbabilities(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(2, 0))
	circuit.Y(0)

	state := Must(alqontrol.GetStatevector(t.Context(), circuit))

	RequireEqual(t, Must(state.NumQubits()), 2)
	RequireEqual(t, Must(state.Amplitudes()), []complex128{0, 1i, 0, 0})
	RequireEqual(t, Must(state.Amplitude(1)), 1i)
	RequireEqual(t, Must(state.Probabilities()), []float64{0, 1, 0, 0})
	RequireEqual(t, Must(state.ProbabilitiesDict()), map[string]float64{"01": 1})
	_, err := state.Amplitude(4)
	RequireRefused(t, err, alqontrol.InvalidInput, "there is no amplitude 4: the state has 4")
}

func TestAStateIsMadeFromALabelEvolvedSampledAndMeasured(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(2, 0))
	circuit.CX(0, 1)
	start := Must(alqontrol.StatevectorFromLabel("0+"))
	seed := uint64(3)

	pair := Must(start.Evolve(t.Context(), circuit))
	counts := Must(pair.SampleCounts(t.Context(), 1000, &seed))
	value, after, err := pair.Measure(t.Context(), []int{1}, &seed)

	RequireEqual(t, err, nil)
	RequireEqual(t, len(counts), 2)
	RequireEqual(t, counts["00"]+counts["11"], 1000)
	RequireEqual(t, Must(pair.SampleCounts(t.Context(), 1000, &seed)), counts)
	RequireEqual(t, Must(after.ProbabilitiesDict())[value+value] > 0.999, true)
	every, _, err := after.Measure(t.Context(), nil, nil)
	RequireEqual(t, err, nil)
	RequireEqual(t, every, value+value)
	_, err = alqontrol.StatevectorFromLabel("0x")
	RequireRefused(t, err, alqontrol.InvalidInput, "x")
	_, err = pair.SampleCounts(t.Context(), -1, nil)
	RequireRefused(t, err, alqontrol.InvalidInput, "shots")
}

func TestAStateThatIsClosedIsRefused(t *testing.T) {
	state := Must(alqontrol.GetStatevector(t.Context(), Must(alqontrol.NewQuantumCircuit(1, 0))))
	amplitudes := Must(state.Amplitudes())

	state.Close()
	state.Close()

	_, err := state.ProbabilitiesDict()
	RequireRefused(t, err, alqontrol.InvalidInput, "the Statevector is closed")
	RequireEqual(t, amplitudes, []complex128{1, 0})
}

func TestAStateOfManyQubitsGivesNumbersAndRefusesATextForEachValue(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(21, 0))
	circuit.X(20)

	state := Must(alqontrol.GetStatevector(t.Context(), circuit))
	defer state.Close()

	RequireEqual(t, Must(state.Amplitudes())[1<<20], complex(1, 0))
	_, err := state.ProbabilitiesDict()
	RequireRefused(t, err, alqontrol.Unsupported, "for 20 qubits at most, and the state has 21: use Probabilities")
}

func TestACircuitOf500QubitsHasAnExpectationValueThoughNoState(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(500, 0))
	circuit.H(0)
	for qubit := range 499 {
		circuit.CX(qubit, qubit+1)
	}
	observable := Must(alqontrol.NewSparsePauliOp([]string{strings.Repeat("X", 500)}, []float64{1}))

	value := Must(alqontrol.GetExpectationValue(t.Context(), circuit, observable))

	RequireEqual(t, IsNear(value, 1), true)
	_, err := alqontrol.GetStatevector(t.Context(), circuit)
	RequireRefused(t, err, alqontrol.Unsupported, "qubits")
}

func TestAnObservableIsEstimatedOnNoisyQubits(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(1, 0))
	circuit.H(0)
	observable := Must(alqontrol.NewSparsePauliOp([]string{"X"}, []float64{1}))
	options := &alqontrol.SimulationOptions{Shots: 10, Noise: &alqontrol.NoiseModel{PhaseFlip: 1}}

	value := Must(alqontrol.EstimateExpectationValue(t.Context(), circuit, observable, options))

	RequireEqual(t, IsNear(value, -1), true)
}

func TestAGradientIsInTheOrderOfTheParametersOfTheCircuit(t *testing.T) {
	// Its state is expected to measure cos(a) * cos(b) of ZZ.
	program := "input float b; input float a; qubit[2] q; rx(a) q[0]; ry(b) q[1];"
	circuit := Must(alqontrol.QuantumCircuitFromQASM(program))
	energy := Must(alqontrol.NewSparsePauliOp([]string{"ZZ"}, []float64{2}))

	values := map[string]float64{"a": 0.7, "b": 0.3}
	gradient := Must(alqontrol.GetGradient(t.Context(), circuit, values, energy))

	RequireEqual(t, circuit.Parameters(), []string{"b", "a"})
	RequireEqual(t, IsNear(gradient[0], -2*math.Cos(0.7)*math.Sin(0.3)), true)
	RequireEqual(t, IsNear(gradient[1], -2*math.Sin(0.7)*math.Cos(0.3)), true)
}

func TestSomeGatesAndQubitsHaveNoiseOfTheirOwn(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(2, 0))
	circuit.X(0)
	circuit.X(1)
	circuit.CX(0, 1)
	circuit.MeasureAll()
	flip := alqontrol.LocalNoise{Gate: "x", Qubits: []int{0}, Noise: alqontrol.NoiseModel{BitFlip: 1}}
	pair := alqontrol.LocalNoise{Qubits: []int{1, 0}, Noise: alqontrol.NoiseModel{DepolarizingPair: 1}}
	options := &alqontrol.SimulationOptions{Shots: 100, Noise: &alqontrol.NoiseModel{}}

	options.Noise.Local = []alqontrol.LocalNoise{flip}
	flipped := Must(alqontrol.Simulate(t.Context(), circuit, options))
	options.Noise.Local = []alqontrol.LocalNoise{flip, pair}
	mixed := Must(alqontrol.Simulate(t.Context(), circuit, options))

	RequireEqual(t, flipped.GetCounts(), map[string]int{"10": 100})
	RequireEqual(t, len(mixed.GetCounts()), 4)
}
