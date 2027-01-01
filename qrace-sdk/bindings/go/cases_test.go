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
	"errors"
	"fmt"
	"maps"
	"os"
	"path/filepath"
	"testing"

	qrace "github.com/qrace-org/qrace-go/sdk"
	. "github.com/qrace-org/qrace-go/sdk/internal/testutils"
)

// outcome is all that is known of a case, by name.
type outcome = map[string]any

var themes = map[string]qrace.Theme{
	"":      qrace.ThemeLight,
	"light": qrace.ThemeLight,
	"dark":  qrace.ThemeDark,
}

var entanglements = map[string]qrace.Entanglement{
	"":               qrace.EntanglementReverseLinear,
	"reverse_linear": qrace.EntanglementReverseLinear,
	"linear":         qrace.EntanglementLinear,
	"circular":       qrace.EntanglementCircular,
	"full":           qrace.EntanglementFull,
}

// gates applies the gate of each name, with the angles a and on the qubits q.
var gates = map[string]func(circuit *qrace.QuantumCircuit, a []float64, q []int){
	"h":     func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.H(q[0]) },
	"x":     func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.X(q[0]) },
	"y":     func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.Y(q[0]) },
	"z":     func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.Z(q[0]) },
	"s":     func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.S(q[0]) },
	"sdg":   func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.Sdg(q[0]) },
	"t":     func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.T(q[0]) },
	"tdg":   func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.Tdg(q[0]) },
	"sx":    func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.SX(q[0]) },
	"id":    func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.ID(q[0]) },
	"reset": func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.Reset(q[0]) },
	"p":     func(c *qrace.QuantumCircuit, a []float64, q []int) { c.P(a[0], q[0]) },
	"rx":    func(c *qrace.QuantumCircuit, a []float64, q []int) { c.RX(a[0], q[0]) },
	"ry":    func(c *qrace.QuantumCircuit, a []float64, q []int) { c.RY(a[0], q[0]) },
	"rz":    func(c *qrace.QuantumCircuit, a []float64, q []int) { c.RZ(a[0], q[0]) },
	"u":     func(c *qrace.QuantumCircuit, a []float64, q []int) { c.U(a[0], a[1], a[2], q[0]) },
	"cx":    func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.CX(q[0], q[1]) },
	"cy":    func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.CY(q[0], q[1]) },
	"cz":    func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.CZ(q[0], q[1]) },
	"ch":    func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.CH(q[0], q[1]) },
	"cp":    func(c *qrace.QuantumCircuit, a []float64, q []int) { c.CP(a[0], q[0], q[1]) },
	"crx":   func(c *qrace.QuantumCircuit, a []float64, q []int) { c.CRX(a[0], q[0], q[1]) },
	"cry":   func(c *qrace.QuantumCircuit, a []float64, q []int) { c.CRY(a[0], q[0], q[1]) },
	"crz":   func(c *qrace.QuantumCircuit, a []float64, q []int) { c.CRZ(a[0], q[0], q[1]) },
	"cu":    func(c *qrace.QuantumCircuit, a []float64, q []int) { c.CU(a[0], a[1], a[2], a[3], q[0], q[1]) },
	"swap":  func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.Swap(q[0], q[1]) },
	"ccx":   func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.CCX(q[0], q[1], q[2]) },
	"cswap": func(c *qrace.QuantumCircuit, _ []float64, q []int) { c.CSwap(q[0], q[1], q[2]) },
}

// TestACaseGivesWhatRustGives runs the cases that every wrapper passes.
func TestACaseGivesWhatRustGives(t *testing.T) {
	cases, expected := ReadCases(t)
	for _, test := range cases {
		t.Run(test.Name, func(t *testing.T) {
			if difference := FindDifference(getOutcomeOrError(t, test), expected[test.Name]); difference != "" {
				t.Fatal(difference)
			}
		})
	}
}

// getOutcomeOrError gives the error of the first call that fails, which Must panics with, in place of the outcome.
func getOutcomeOrError(t *testing.T, test Case) (known outcome) {
	defer func() {
		fault := recover()
		if fault == nil {
			return
		}
		err, _ := fault.(error)
		var refused *qrace.Error
		if !errors.As(err, &refused) {
			panic(fault)
		}
		known = outcome{"error": outcome{
			"kind": refused.Kind.String(), "line": refused.Line, "column": refused.Column, "message": refused.Message,
		}}
	}()
	return getOutcome(t, test)
}

func getOutcome(t *testing.T, test Case) outcome {
	if test.Counts != nil {
		counts := map[string]int{}
		for _, entry := range test.Counts {
			counts[entry.Name] = int(entry.Number)
		}
		return describeCounts(test, counts)
	}
	known := outcome{}
	if test.IsFormatted {
		known["formatted"] = Must(qrace.FormatQASM(*test.QASM))
	}
	if test.IsConverted {
		known["converted"] = Must(qrace.ConvertQASM2(*test.QASM))
	}
	if test.Search != nil {
		search := test.Search
		known["optimal_num_iterations"] = Must(qrace.OptimalNumIterations(search.NumSolutions, search.NumQubits))
	}
	unassigned := startCircuit(test)
	makeCalls(unassigned, test.Calls)
	maps.Copy(known, describeUnassigned(test, unassigned))
	if test.HasGradient {
		observable := makeObservable(test.Observable)
		known["gradient"] = Must(qrace.GetGradient(t.Context(), unassigned, test.Values, observable))
	}
	maps.Copy(known, describeAssigned(t, test, Must(unassigned.AssignParameters(test.Values))))
	return known
}

// describeUnassigned is what is asked of the circuit before its parameters have values.
func describeUnassigned(test Case, circuit *qrace.QuantumCircuit) outcome {
	known := outcome{
		"num_qubits": circuit.NumQubits(),
		"num_clbits": circuit.NumClbits(),
		"qregs":      describeRegisters(circuit.QRegs()),
		"cregs":      describeRegisters(circuit.CRegs()),
		"parameters": circuit.Parameters(),
	}
	if test.CallsOnCopy != nil {
		copied := circuit.Copy()
		makeCalls(copied, test.CallsOnCopy)
		known["qasm_of_copy"] = Must(copied.ToQASM())
	}
	if test.Combinations != nil {
		programs := []string{}
		for _, combination := range test.Combinations {
			programs = append(programs, Must(combine(circuit, combination).ToQASM()))
		}
		known["combinations"] = programs
	}
	// After the calls on the copy, which leave the circuit as it is.
	known["qasm"] = Must(circuit.ToQASM())
	return known
}

// describeAssigned is what is asked of the circuit once its parameters have values.
func describeAssigned(t *testing.T, test Case, circuit *qrace.QuantumCircuit) outcome {
	drawings := []string{}
	for _, drawing := range test.Drawings {
		drawings = append(drawings, draw(circuit, drawing))
	}
	known := describeSize(circuit)
	known["text"] = Must(circuit.Draw(nil))
	known["svg"] = Must(circuit.DrawSVG(nil))
	known["latex"] = Must(circuit.DrawLaTeX(nil))
	known["drawings"] = drawings
	if test.Run != nil {
		maps.Copy(known, describeRun(t, test, circuit))
	}
	if test.HasState {
		maps.Copy(known, describeState(t, test, circuit))
	}
	if test.HasExpectationValue {
		observable := makeObservable(test.Observable)
		known["expectation_value"] = Must(qrace.GetExpectationValue(t.Context(), circuit, observable))
	}
	if test.Measured != nil {
		known["counts_of_shots"] = ToEntries(Must(qrace.GetCountsOfShots(circuit, test.Measured)))
	}
	if test.Fit != nil {
		known["fitted"] = describeFit(t, test, circuit)
	}
	return known
}

func describeRegisters(registers []qrace.Register) []Entry {
	entries := []Entry{}
	for _, register := range registers {
		entries = append(entries, Entry{Name: register.Name, Number: float64(register.Size)})
	}
	return entries
}

func describeSize(circuit *qrace.QuantumCircuit) outcome {
	return outcome{
		"depth":     Must(circuit.Depth()),
		"size":      Must(circuit.Size()),
		"count_ops": ToEntries(Must(circuit.CountOps())),
	}
}

func describeRun(t *testing.T, test Case, circuit *qrace.QuantumCircuit) outcome {
	run := test.Run
	options := &qrace.SimulationOptions{Shots: run.Shots, Seed: run.Seed, MaxQubits: run.MaxQubits}
	if noise := run.Noise; noise != nil {
		options.Noise = &qrace.NoiseModel{
			BitFlip:              noise.BitFlip,
			PhaseFlip:            noise.PhaseFlip,
			Depolarizing:         noise.Depolarizing,
			DepolarizingTwoQubit: noise.DepolarizingTwoQubit,
			Readout0As1:          noise.Readout0As1,
			Readout1As0:          noise.Readout1As0,
		}
		if times := noise.Relaxation; times != nil {
			options.Noise.Relaxation = &qrace.Relaxation{T1: times.T1, T2: times.T2, GateSeconds: times.GateSeconds}
		}
	}
	result := Must(qrace.Simulate(t.Context(), circuit, options))
	known := describeCounts(test, result.GetCounts())
	known["shots"] = result.Shots
	known["seed"] = result.Seed
	return known
}

func describeCounts(test Case, counts map[string]int) outcome {
	options := &qrace.HistogramOptions{
		Scale:                   test.Histogram.Scale,
		Theme:                   themes[test.Histogram.Theme],
		ShouldShowProbabilities: test.Histogram.ShouldShowProbabilities,
	}
	known := outcome{
		"counts":    ToEntries(counts),
		"histogram": Must(qrace.DrawHistogramSVG(counts, options)),
	}
	if test.Observable != nil {
		observable := makeObservable(test.Observable)
		maps.Copy(known, describeObservable(observable))
		known["expectation_value_of_counts"] = Must(qrace.GetExpectationValueOfCounts(counts, observable))
	}
	return known
}

func describeState(t *testing.T, test Case, circuit *qrace.QuantumCircuit) outcome {
	state := Must(qrace.GetStatevector(t.Context(), circuit))
	amplitudes := [][2]float64{}
	for index, amplitude := range Must(state.Amplitudes()) {
		RequireEqual(t, Must(state.Amplitude(index)), amplitude)
		amplitudes = append(amplitudes, [2]float64{real(amplitude), imag(amplitude)})
	}
	known := outcome{
		"amplitudes":         amplitudes,
		"probabilities":      Must(state.Probabilities()),
		"probabilities_dict": ToEntries(Must(state.ProbabilitiesDict())),
	}
	if test.Observable != nil {
		observable := makeObservable(test.Observable)
		maps.Copy(known, describeObservable(observable))
		known["expectation_value_of_state"] = Must(state.ExpectationValue(observable))
	}
	return known
}

func describeObservable(observable *qrace.SparsePauliOp) outcome {
	terms := []Entry{}
	for _, term := range observable.ToList() {
		terms = append(terms, Entry{Name: term.Label, Number: term.Coefficient})
	}
	return outcome{"observable": terms, "num_qubits_of_observable": observable.NumQubits()}
}

// describeFit is what a circuit is once it is fitted. Its program is not in it: the last digits of its angles differ
// between processors.
func describeFit(t *testing.T, test Case, circuit *qrace.QuantumCircuit) outcome {
	target := makeTarget(test.Fit)
	options := &qrace.TranspileOptions{
		OptimizationLevel: test.Fit.OptimizationLevel,
		InitialLayout:     test.Fit.InitialLayout,
		ShouldResetQubits: test.Fit.ShouldResetQubits,
	}
	fitted := Must(qrace.Transpile(t.Context(), circuit, target, options))

	known := describeSize(fitted.Circuit)
	known["qubits"] = target.Qubits()
	known["coupling_map"] = target.CouplingMap()
	known["initial_layout"] = fitted.InitialLayout
	known["final_layout"] = fitted.FinalLayout
	if test.Run != nil {
		maps.Copy(known, describeRun(t, test, fitted.Circuit))
	}
	return known
}

func startCircuit(test Case) *qrace.QuantumCircuit {
	switch {
	case test.QASM != nil:
		return Must(qrace.QuantumCircuitFromQASM(*test.QASM))
	case test.QASMFile != nil:
		return Must(qrace.QuantumCircuitFromQASMFile(filepath.Join(CasesFolder, *test.QASMFile)))
	case test.Algorithm != nil:
		return makeAlgorithm(test.Algorithm)
	default:
		return Must(qrace.NewQuantumCircuit(test.Circuit.Qubits, test.Circuit.Clbits))
	}
}

func makeAlgorithm(algorithm *Algorithm) *qrace.QuantumCircuit {
	numQubits := algorithm.NumQubits
	// Go has no reps to leave out: these are what the other languages have then.
	getReps := func(usual int) int {
		if algorithm.Reps != nil {
			return *algorithm.Reps
		}
		return usual
	}
	switch algorithm.Name {
	case "qft":
		return Must(qrace.QFT(numQubits))
	case "phase_estimation":
		return Must(qrace.PhaseEstimation(numQubits, Must(qrace.QuantumCircuitFromQASM(algorithm.Unitary))))
	case "grover_oracle":
		return Must(qrace.GroverOracle(algorithm.MarkedStates))
	case "grover_operator":
		oracle := Must(qrace.QuantumCircuitFromQASM(algorithm.Oracle))
		if algorithm.StatePreparation == nil {
			return Must(qrace.GroverOperator(oracle, nil))
		}
		statePreparation := Must(qrace.QuantumCircuitFromQASM(*algorithm.StatePreparation))
		return Must(qrace.GroverOperator(oracle, statePreparation))
	case "real_amplitudes":
		return Must(qrace.RealAmplitudes(numQubits, entanglements[algorithm.Entanglement], getReps(3)))
	case "efficient_su2":
		return Must(qrace.EfficientSU2(numQubits, entanglements[algorithm.Entanglement], getReps(3)))
	case "qaoa_ansatz":
		return Must(qrace.QAOAAnsatz(makeObservable(algorithm.CostOperator), getReps(1)))
	case "adder":
		return Must(qrace.Adder(numQubits))
	case "multiplier":
		return Must(qrace.Multiplier(numQubits))
	case "prepare_state":
		amplitudes := []complex128{}
		for _, amplitude := range algorithm.Amplitudes {
			amplitudes = append(amplitudes, complex(amplitude[0], amplitude[1]))
		}
		return Must(qrace.PrepareState(amplitudes))
	default:
		panic(fmt.Sprintf("no algorithm %q", algorithm.Name))
	}
}

func makeCalls(circuit *qrace.QuantumCircuit, calls []Call) {
	for _, call := range calls {
		switch call.Method {
		case "add_quantum_register":
			circuit.AddQuantumRegister(call.Size, call.Name)
		case "add_classical_register":
			circuit.AddClassicalRegister(call.Size, call.Name)
		case "append":
			circuit.Append(call.Name, call.Params, call.Qubits)
		case "barrier":
			circuit.Barrier(call.Qubits...)
		case "delay":
			circuit.Delay(call.Params[0], call.Qubits, call.Unit)
		case "measure":
			circuit.Measure(call.Qubits, call.Clbits)
		case "measure_all":
			circuit.MeasureAll()
		default:
			gates[call.Method](circuit, call.Params, call.Qubits)
		}
	}
}

func combine(circuit *qrace.QuantumCircuit, combination Combination) *qrace.QuantumCircuit {
	switch combination.Method {
	case "compose":
		other := Must(qrace.QuantumCircuitFromQASM(combination.QASM))
		return Must(circuit.Compose(other, combination.Qubits, combination.Clbits))
	case "inverse":
		return Must(circuit.Inverse())
	case "control":
		return Must(circuit.Control(combination.NumCtrlQubits))
	case "power":
		return Must(circuit.Power(combination.Exponent))
	default:
		panic(fmt.Sprintf("no combination %q", combination.Method))
	}
}

func draw(circuit *qrace.QuantumCircuit, drawing Drawing) string {
	switch drawing.Output {
	case "text":
		return Must(circuit.Draw(&qrace.DrawOptions{Fold: drawing.Fold}))
	case "svg":
		options := &qrace.SVGOptions{Fold: drawing.Fold, Width: drawing.Width, Scale: drawing.Scale, Theme: themes[drawing.Theme]}
		return Must(circuit.DrawSVG(options))
	case "latex":
		return Must(circuit.DrawLaTeX(&qrace.LaTeXOptions{Fold: drawing.Fold}))
	default:
		panic(fmt.Sprintf("no output %q", drawing.Output))
	}
}

func makeObservable(terms []Entry) *qrace.SparsePauliOp {
	labels, coefficients := []string{}, []float64{}
	for _, term := range terms {
		labels = append(labels, term.Name)
		coefficients = append(coefficients, term.Number)
	}
	return Must(qrace.NewSparsePauliOp(labels, coefficients))
}

func makeTarget(fit *Fit) *qrace.Target {
	if fit.DeviceConfig != nil {
		text := Must(os.ReadFile(filepath.Join(CasesFolder, *fit.DeviceConfig)))
		return Must(qrace.TargetFromDeviceConfig(string(text)))
	}
	return Must(qrace.NewTarget(fit.NumQubits, fit.CouplingMap, fit.BasisGates))
}
