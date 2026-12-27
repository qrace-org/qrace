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
	"strings"
	"testing"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
	. "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/testutils"
)

func TestACircuitHasAsManyQubitsAndBitsAsItIsGiven(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(3, 2))
	circuit.AddQuantumRegister(1, "ancilla")

	RequireEqual(t, circuit.QRegs(), []alqontrol.Register{{Name: "q", Size: 3}, {Name: "ancilla", Size: 1}})
	RequireEqual(t, circuit.CRegs(), []alqontrol.Register{{Name: "c", Size: 2}})
	RequireEqual(t, circuit.NumQubits(), 4)
	RequireEqual(t, circuit.NumClbits(), 2)
}

func TestACircuitIsReadFromAFile(t *testing.T) {
	circuit := Must(alqontrol.QuantumCircuitFromQASMFile("../../examples/bell.qasm"))

	RequireEqual(t, Must(circuit.CountOps()), Must(MakeBellPair().CountOps()))
}

func TestAFileThatIsNoneOrAFolderIsRefused(t *testing.T) {
	for _, file := range []string{"../../examples/none.qasm", "../../examples"} {
		_, err := alqontrol.QuantumCircuitFromQASMFile(file)
		RequireRefused(t, err, alqontrol.InvalidInput, file)
	}
}

func TestAMistakeInAProgramIsAnErrorWithWhereItIs(t *testing.T) {
	_, err := alqontrol.QuantumCircuitFromQASM("qubit q;\n\n  ¤")

	refused := RequireRefused(t, err, alqontrol.InvalidInput, "unexpected character '¤'")
	RequireEqual(t, []int{refused.Line, refused.Column}, []int{3, 3})
	RequireEqual(t, err.Error(), refused.Message)
}

func TestNoQubitsAreEveryQubitToABarrierAndToADelay(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(2, 0))
	circuit.Barrier()
	circuit.Barrier(0, 1)
	circuit.Delay(1, nil, "ns")
	circuit.Delay(2, []int{1}, "us")

	requireEnd(t, circuit, "barrier;\nbarrier q[0], q[1];\ndelay[1ns];\ndelay[2us] q[1];\n")
}

func TestOnceAMethodHasFailedTheCircuitIsNotUsed(t *testing.T) {
	failed := Must(alqontrol.NewQuantumCircuit(2, 2))
	failed.H(2)
	failed.Measure([]int{0, 1}, []int{0})
	good := Must(alqontrol.NewQuantumCircuit(2, 0))
	observable := Must(alqontrol.NewSparsePauliOp([]string{"ZZ"}, []float64{1}))
	target := Must(alqontrol.NewTarget(2, [][2]int{{0, 1}}, []string{"cz"}))

	RequireRefused(t, failed.Err(), alqontrol.InvalidInput, "there is no qubit 2")
	for name, err := range map[string]error{
		"Copy":                failed.Copy().Err(),
		"AssignParameters":    getError(failed.AssignParameters(nil)),
		"Compose":             getError(failed.Compose(good, nil, nil)),
		"Compose, as other":   getError(good.Compose(failed, nil, nil)),
		"Inverse":             getError(failed.Inverse()),
		"Control":             getError(failed.Control(1)),
		"Power":               getError(failed.Power(1)),
		"Depth":               getError(failed.Depth()),
		"Size":                getError(failed.Size()),
		"CountOps":            getError(failed.CountOps()),
		"Instructions":        getError(failed.Instructions()),
		"ToQASM":              getError(failed.ToQASM()),
		"Draw":                getError(failed.Draw(nil)),
		"DrawSVG":             getError(failed.DrawSVG(nil)),
		"DrawLaTeX":           getError(failed.DrawLaTeX(nil)),
		"PhaseEstimation":     getError(alqontrol.PhaseEstimation(1, failed)),
		"GroverOperator":      getError(alqontrol.GroverOperator(failed, nil)),
		"GroverOperator from": getError(alqontrol.GroverOperator(good, failed)),
		"GetCountsOfShots":    getError(alqontrol.GetCountsOfShots(failed, nil)),
		"Simulate":            getError(alqontrol.Simulate(t.Context(), failed, nil)),
		"GetStatevector":      getError(alqontrol.GetStatevector(t.Context(), failed)),
		"GetExpectationValue": getError(alqontrol.GetExpectationValue(t.Context(), failed, observable)),
		"GetGradient":         getError(alqontrol.GetGradient(t.Context(), failed, nil, observable)),
		"Transpile":           getError(alqontrol.Transpile(t.Context(), failed, target, nil)),
	} {
		t.Run(name, func(t *testing.T) { RequireEqual(t, err, failed.Err()) })
	}
}

func TestACircuitListsWhatItDoes(t *testing.T) {
	circuit := Must(alqontrol.QuantumCircuitFromQASM(`include "stdgates.inc"; qubit[2] q; bit[2] c; bit d; negctrl @ rx(0.5) q[1], q[0];` +
		` c = measure q; d = measure q[0];` +
		` if (c == 2) { x q[1]; if (d) { delay[2s] q[0]; } } else { h q[0]; }`))

	instructions := Must(circuit.Instructions())

	RequireEqual(t, len(instructions), 5)
	crx, measurement, branch := instructions[0], instructions[2], instructions[4]
	RequireEqual(t, crx.Name, "crx_o0")
	RequireEqual(t, crx.Params, []float64{0.5})
	RequireEqual(t, crx.Qubits, []int{1, 0})
	RequireEqual(t, crx.Condition == nil, true)
	RequireEqual(t, measurement.Name, "measure")
	RequireEqual(t, measurement.Clbits, []int{1})
	RequireEqual(t, *branch.Condition, alqontrol.Condition{Clbits: []int{0, 1}, Values: []uint64{2}})
	RequireEqual(t, branch.IfBlock[0].Name, "x")
	RequireEqual(t, branch.ElseBlock[0].Name, "h")
	inner := branch.IfBlock[1]
	RequireEqual(t, *inner.Condition, alqontrol.Condition{Clbits: []int{2}, Values: []uint64{1}})
	RequireEqual(t, inner.IfBlock[0].Params, []float64{2})
}

func TestANameInAnAngleIsANewParameterOfTheCircuit(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(1, 0))

	circuit.AppendExpressions("rx", []string{"2 * theta"}, []int{0})
	circuit.AppendExpressions("rz", []string{"theta + phi"}, []int{0})

	RequireEqual(t, circuit.Err(), nil)
	RequireEqual(t, circuit.Parameters(), []string{"theta", "phi"})
	circuit.AppendExpressions("rx", []string{"2 *"}, []int{0})
	RequireRefused(t, circuit.Err(), alqontrol.InvalidInput, "cannot be read")
}

func TestAParameterIsGivenAValueInANewCircuit(t *testing.T) {
	program := "input float theta; input float phi; qubit q; rx(theta) q; rz(phi) q;"
	circuit := Must(alqontrol.QuantumCircuitFromQASM(program))

	assigned := Must(circuit.AssignParameters(map[string]float64{"phi": 0.5}))

	RequireEqual(t, assigned.Parameters(), []string{"theta"})
	RequireEqual(t, circuit.Parameters(), []string{"theta", "phi"})
	_, err := circuit.AssignParameters(map[string]float64{"lam": 1})
	RequireRefused(t, err, alqontrol.InvalidInput, "no input named 'lam'")
}

func TestACopyIsApartFromItsCircuit(t *testing.T) {
	circuit := MakeBellPair()
	program := Must(circuit.ToQASM())

	changed := circuit.Copy()
	changed.X(1)
	circuit.MeasureAll()

	RequireEqual(t, Must(changed.ToQASM()), program+"x q[1];\n")
	RequireEqual(t, circuit.NumClbits(), 4)
	RequireEqual(t, changed.NumClbits(), 2)
}

func TestACircuitMadeOfOthersLeavesThemAsTheyAre(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(3, 0))
	circuit.H(0)
	flip := Must(alqontrol.NewQuantumCircuit(1, 0))
	flip.X(0)

	composed := Must(circuit.Compose(Must(flip.Control(1)), []int{2, 0}, nil))

	requireEnd(t, composed, "h q[0];\ncx q[2], q[0];\n")
	RequireEqual(t, Must(circuit.Size()), 1)
	RequireEqual(t, flip.NumQubits(), 1)
}

func TestAProgramIsFormattedAndOneOfOpenQASM2Converted(t *testing.T) {
	program := "OPENQASM 2.0;\ninclude \"qelib1.inc\";"

	RequireEqual(t, Must(alqontrol.FormatQASM("qubit   q;h    q;")), "qubit q;\nh q;\n")
	RequireEqual(t, Must(alqontrol.ConvertQASM2(program)), "OPENQASM 3.0;\ninclude \"stdgates.inc\";")
}

func requireEnd(t *testing.T, circuit *alqontrol.QuantumCircuit, end string) {
	t.Helper()
	if program := Must(circuit.ToQASM()); !strings.HasSuffix(program, end) {
		t.Fatalf("%s does not end with %s", program, end)
	}
}
