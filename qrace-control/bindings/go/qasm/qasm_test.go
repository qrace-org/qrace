// This code is part of rfqontrol.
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

package qasm_test

import (
	"encoding/json"
	"errors"
	"os"
	"strings"
	"testing"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qasm"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

const (
	dataFolder = "../../../crates/rfqontrol/examples/data/"
	shots      = 16
)

func readFile(t *testing.T, name string) string {
	t.Helper()
	text, err := os.ReadFile(dataFolder + name)
	if err != nil {
		t.Fatal(err)
	}
	return string(text)
}

func TestAProgramIsParsedToItsSyntaxTree(t *testing.T) {
	text, err := qasm.Parse(readFile(t, "program.qasm"))
	if err != nil {
		t.Fatal(err)
	}

	var tree struct {
		Version    string `json:"version"`
		Statements []struct {
			Node string `json:"node"`
		} `json:"statements"`
	}
	if err := json.Unmarshal([]byte(text), &tree); err != nil {
		t.Fatal(err)
	}
	nodes := make([]string, 0, len(tree.Statements))
	for _, statement := range tree.Statements {
		nodes = append(nodes, statement.Node)
	}
	expected := "Include QubitDeclaration ClassicalDeclaration QuantumReset QuantumGate QuantumMeasurementStatement"
	if tree.Version != "3" || strings.Join(nodes, " ") != expected {
		t.Errorf("version %q, statements %v", tree.Version, nodes)
	}
}

func TestAProgramIsConvertedToAScheduleTheNextStageTakes(t *testing.T) {
	text, err := qasm.ConvertToSchedule(readFile(t, "program.qasm"))
	if err != nil {
		t.Fatal(err)
	}

	var gates struct {
		Repetitions uint32 `json:"repetitions"`
		Operations  []struct {
			Name     string `json:"name"`
			AcqLabel string `json:"acq_label"`
		} `json:"operations"`
	}
	if err := json.Unmarshal([]byte(text), &gates); err != nil {
		t.Fatal(err)
	}
	if gates.Repetitions != 1 || len(gates.Operations) != 3 {
		t.Fatalf("the schedule is %s", text)
	}
	if last := gates.Operations[2]; last.Name != "Measure" || last.AcqLabel != "c" {
		t.Errorf("the last operation is %+v", last)
	}
	timed, err := schedule.CompileToDevice(text, readFile(t, "device_config.yaml"))
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(timed, "ThresholdedIQIntegration") {
		t.Errorf("the timed schedule has no thresholded acquisition: %s", timed)
	}
}

func TestAProgramThatComputesIsConvertedAsTheOneWrittenOut(t *testing.T) {
	computed := `
		qubit[2] q;
		let pair = q[0] ++ q[1];
		float theta = pi;
		int turn = 0;
		while (turn < 3) {
			switch (turn) {
				case 0 { rx(theta) pair[0]; }
				default { rz(theta) pair[turn - 1]; }
			}
			theta /= 2;
			turn += 1;
		}`
	written := "qubit[2] q; rx(pi) q[0]; rz(pi / 2) q[0]; rz(pi / 4) q[1];"

	got, err := qasm.ConvertToSchedule(computed)
	if err != nil {
		t.Fatal(err)
	}
	want, err := qasm.ConvertToSchedule(written)
	if err != nil {
		t.Fatal(err)
	}
	if got != want {
		t.Errorf("the schedule is %s, not %s", got, want)
	}
}

func TestAProgramWithCalibrationsIsConvertedToPulses(t *testing.T) {
	program := readFile(t, "calibrated.qasm")
	tree, err := qasm.Parse(program)
	if err != nil {
		t.Fatal(err)
	}
	// The body of a calibration is statements, with the types of OpenPulse.
	if !strings.Contains(tree, `"node":"PortType"`) {
		t.Errorf("the tree has no port: %s", tree)
	}

	text, err := qasm.ConvertToSchedule(program)
	if err != nil {
		t.Fatal(err)
	}

	var pulses struct {
		Clocks     map[string]float64 `json:"clocks"`
		Operations []struct {
			Name     string `json:"name"`
			Port     string `json:"port"`
			AcqLabel string `json:"acq_label"`
		} `json:"operations"`
	}
	if err := json.Unmarshal([]byte(text), &pulses); err != nil {
		t.Fatal(err)
	}
	if pulses.Clocks["q0.01"] != 5.1e9 || pulses.Clocks["q0.ro"] != 7.2e9 {
		t.Errorf("the clocks are %v", pulses.Clocks)
	}
	names := make([]string, 0, len(pulses.Operations))
	for _, operation := range pulses.Operations {
		names = append(names, operation.Name)
	}
	expected := "Reset DRAGPulse SquarePulse IdlePulse ThresholdedIQIntegration"
	if strings.Join(names, " ") != expected {
		t.Fatalf("the operations are %v", names)
	}
	if last := pulses.Operations[4]; last.Port != "q0:res" || last.AcqLabel != "c" {
		t.Errorf("the acquisition is %+v", last)
	}
	compiled, err := qblox.CompileProgram(
		program, readFile(t, "device_config.yaml"), readFile(t, "hardware_config.json"), shots,
	)
	if err != nil {
		t.Fatal(err)
	}
	mapping := compiled["cluster0"].Modules[4].Sequencers[0].AcqHardwareMapping
	if len(mapping) != 1 || mapping[0].AcqLabel != "c" {
		t.Errorf("the acquisitions are %+v", mapping)
	}
}

func TestAProgramIsCompiledInOneCall(t *testing.T) {
	compiled, err := qblox.CompileProgram(
		readFile(t, "program.qasm"), readFile(t, "device_config.yaml"),
		readFile(t, "hardware_config.json"), shots,
	)
	if err != nil {
		t.Fatal(err)
	}

	cluster := compiled["cluster0"]
	if cluster.Repetitions != shots {
		t.Errorf("repetitions %d", cluster.Repetitions)
	}
	mapping := cluster.Modules[4].Sequencers[0].AcqHardwareMapping
	if len(mapping) != 1 || mapping[0].AcqLabel != "c" || mapping[0].Protocol != qblox.ThresholdedIQIntegration {
		t.Errorf("the acquisitions are %+v", mapping)
	}
}

func TestAProgramThatIsRefusedSaysWhere(t *testing.T) {
	device, hardware := readFile(t, "device_config.yaml"), readFile(t, "hardware_config.json")
	cases := []struct {
		name, program string
		kind          rfqontrol.ErrorKind
		text          string
		line, column  int
	}{
		{"syntax", "qubit q;\nh q", rfqontrol.InvalidInput, "line 2, column 4: expected ';'", 2, 4},
		{"unknown gate", "qubit q;\nfoo q;", rfqontrol.InvalidInput, "line 2, column 1: there is no gate named 'foo'", 2, 1},
		{"input", "qubit q;\ninput float t;", rfqontrol.Unsupported, "line 2, column 1: 'input'", 2, 1},
		{"no value", "qubit q; int n; rx(n) q;", rfqontrol.InvalidInput, "'n' has no value yet", 1, 20},
		// What the program asks of the device is found after it is converted: it has no place.
		{"no such element", "qubit[2] q; x q[1];", rfqontrol.InvalidInput, "'q1'", 0, 0},
		{"zero byte", "qubit q;\x00 x q;", rfqontrol.InvalidInput, "'program' holds a zero byte", 0, 0},
	}
	for _, test := range cases {
		t.Run(test.name, func(t *testing.T) {
			_, err := qblox.CompileProgram(test.program, device, hardware, shots)

			var failure *rfqontrol.Error
			if !errors.As(err, &failure) {
				t.Fatalf("the error is %v", err)
			}
			if failure.Kind != test.kind || !strings.Contains(failure.Message, test.text) {
				t.Errorf("kind %v, message %q", failure.Kind, failure.Message)
			}
			if failure.Line != test.line || failure.Column != test.column {
				t.Errorf("line %d, column %d", failure.Line, failure.Column)
			}
		})
	}
	for _, convert := range []func(string) (string, error){qasm.Parse, qasm.ConvertToSchedule} {
		text, err := convert("qubit q;\x00")
		if text != "" || !errors.Is(err, &rfqontrol.Error{Kind: rfqontrol.InvalidInput}) {
			t.Errorf("a zero byte gave %q and %v", text, err)
		}
		if _, err := convert("qubit q;\nh q"); err == nil || !strings.Contains(err.Error(), "line 2, column 4") {
			t.Errorf("a syntax error gave %v", err)
		}
	}
}
