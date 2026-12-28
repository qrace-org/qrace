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
	"math"
	"os"
	"reflect"
	"strings"
	"testing"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qasm"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

const (
	dataFolder = "../../../crates/interface/rust/examples/data/"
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
	text, err := convertToSchedule(readFile(t, "program.qasm"))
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
	timed, err := compileToDeviceTexts(text, readFile(t, "device_config.yaml"))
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

	got, err := convertToSchedule(computed)
	if err != nil {
		t.Fatal(err)
	}
	want, err := convertToSchedule(written)
	if err != nil {
		t.Fatal(err)
	}
	if got != want {
		t.Errorf("the schedule is %s, not %s", got, want)
	}
}

func TestAGateOfTheOldLibraryAndAGateWithManyControlsAreFewGates(t *testing.T) {
	cases := []struct {
		program string
		flips   int
	}{
		{"qubit[9] q; ctrl(8) @ x q[0], q[1], q[2], q[3], q[4], q[5], q[6], q[7], q[8];", 734},
		{`include "qelib1.inc"; qubit[5] q; c4x q[0], q[1], q[2], q[3], q[4];`, 58},
		{"qubit[2] q; rzz(0.7) q[0], q[1];", 2},
		{"qubit[2] q; pow(0.5) @ swap q[0], q[1]; pow(0.5) @ swap q[0], q[1];", 6},
	}
	for _, c := range cases {
		schedule, err := convertToSchedule(c.program)
		if err != nil {
			t.Fatalf("%s: %v", c.program, err)
		}
		if flips := strings.Count(schedule, `"name":"CNOT"`); flips != c.flips {
			t.Errorf("%s is %d CNOT, not %d", c.program, flips, c.flips)
		}
	}
}

func TestASweepIsALoopUnlessLoopsAreWrittenOut(t *testing.T) {
	program := "qubit q; for int i in [0:3] { delay[i * 20ns + 40ns] q; x q; }"
	looped, err := convertToSchedule(program)
	if err != nil {
		t.Fatal(err)
	}
	written, err := convertToScheduleWith(program, qasm.Options{LoopStrategy: schedule.Unrolled})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(looped, `"SteppedOperation"`) || strings.Contains(written, `"LoopOperation"`) {
		t.Errorf("the loop is %s, written out %s", looped, written)
	}
}

func TestDtIsAsLongAsTheTimeStepThatIsGiven(t *testing.T) {
	program := "qubit q; box[50dt] { x q; } delay[25dt] q; x q;"
	got, err := convertToScheduleWith(program, qasm.Options{TimeStep: 4e-9})
	if err != nil {
		t.Fatal(err)
	}
	want, err := convertToSchedule("qubit q; box[200ns] { x q; } delay[100ns] q; x q;")
	if err != nil {
		t.Fatal(err)
	}
	if got != want {
		t.Errorf("the schedule is %s, not %s", got, want)
	}
	if !strings.Contains(got, `"duration":2e-7`) {
		t.Errorf("the box has no length of 200 ns in %s", got)
	}

	device, hardware := readFile(t, "device_config.yaml"), readFile(t, "hardware_config.json")
	compiled, err := compileProgramWith(program, device, hardware, shots, qasm.Options{TimeStep: 4e-9})
	if err != nil {
		t.Fatal(err)
	}
	written, err := compileProgram("qubit q; box[200ns] { x q; } delay[100ns] q; x q;", device, hardware, shots)
	if err != nil {
		t.Fatal(err)
	}
	if !sameInstructions(t, compiled, written) {
		t.Error("the program with dt compiles to other instructions than the one with ns")
	}

	_, err = convertToSchedule(program)
	var failure *rfqontrol.Error
	if !errors.As(err, &failure) || failure.Kind != rfqontrol.Unsupported || failure.Line != 1 {
		t.Errorf("dt with no time step fails with %v", err)
	}
	_, err = convertToScheduleWith(program, qasm.Options{TimeStep: -1e-9})
	if !errors.As(err, &failure) || failure.Kind != rfqontrol.InvalidInput {
		t.Errorf("a negative time step fails with %v", err)
	}
	_, err = compileProgram("qubit q; box[30ns] { x q; x q; }", device, hardware, shots)
	if !errors.As(err, &failure) || failure.Kind != rfqontrol.InvalidInput ||
		!strings.Contains(failure.Message, "is given 30 ns and its operations take") {
		t.Errorf("a box that is too short fails with %v", err)
	}
}

func TestARefusalHasItsParts(t *testing.T) {
	for program, want := range map[string]rfqontrol.Detail{
		"qubit[2] a; qubit[3] b; cz a, b;":                               {Kind: "register_sizes_differ", Gate: "cz", Sizes: []uint64{2, 3}},
		"bit c; c[0] = measure $0;":                                      {Kind: "not_a_register", Name: "c", IsOfBits: true},
		"delay[len] $0;":                                                 {Kind: "unknown_value", Name: "len", IsDuration: true},
		"def f() { if (true) { f(); } } f();":                            {Kind: "too_deep", Max: 64},
		"for int i in [0:999999] { for int j in [0:999999] { break; } }": {Kind: "too_much_work", Max: 10_000_000},
	} {
		_, err := convertToSchedule(program)
		var failure *rfqontrol.Error
		if !errors.As(err, &failure) || failure.Detail == nil {
			t.Fatalf("%q fails with %v", program, err)
		}
		if !reflect.DeepEqual(*failure.Detail, want) {
			t.Errorf("%q has the parts %+v", program, *failure.Detail)
		}
	}
}

func TestAProgramIsGivenItsInputsAndTheFilesItIncludes(t *testing.T) {
	program := `
		include "mygates.inc";
		input angle theta;
		input int n;
		input bool flip;
		input duration wait;
		qubit[4] q;
		turn(theta) q[n];
		if (flip) x q[0];
		delay[wait] q[0];`
	options := qasm.Options{
		Inputs: map[string]qasm.Input{
			"theta": qasm.Float(math.Pi / 2), "n": qasm.Int(3), "flip": qasm.Bool(true), "wait": qasm.Float(40e-9),
		},
		Includes: map[string]string{"mygates.inc": "gate turn(a) q { rx(a) q; }"},
	}

	got, err := convertToScheduleWith(program, options)
	if err != nil {
		t.Fatal(err)
	}
	want, err := convertToSchedule("qubit[4] q; rx(pi / 2) q[3]; x q[0]; delay[40ns] q[0];")
	if err != nil {
		t.Fatal(err)
	}
	if got != want {
		t.Errorf("the schedule is %s, not %s", got, want)
	}

	device, hardware := readFile(t, "device_config.yaml"), readFile(t, "hardware_config.json")
	// An array is given its values one after the other, and its dimensions.
	places := qasm.Options{Inputs: map[string]qasm.Input{"places": qasm.Ints([]int64{0, 1, 3, 2}, 2, 2)}}
	indexed, err := convertToScheduleWith(
		"input array[int, 2, 2] places; qubit[4] q; x q[places[1, 0]];", places)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(strings.ReplaceAll(indexed, " ", ""), `"qubit":"q3"`) {
		t.Errorf("the schedule is %s", indexed)
	}
	oneQubit := "input float theta; qubit q; bit c; rx(theta) q; c = measure q;"
	given := qasm.Options{Inputs: map[string]qasm.Input{"theta": qasm.Float(math.Pi)}}
	compiled, err := compileProgramWith(oneQubit, device, hardware, shots, given)
	if err != nil {
		t.Fatal(err)
	}
	written, err := compileProgram("qubit q; bit c; x q; c = measure q;", device, hardware, shots)
	if err != nil {
		t.Fatal(err)
	}
	if !sameInstructions(t, compiled, written) {
		t.Errorf("the instructions differ from those of the program written out")
	}
}

func TestWhatAProgramIsGivenWronglyIsRefused(t *testing.T) {
	program := "input float theta; include \"a.inc\";"
	cases := []struct {
		name         string
		options      qasm.Options
		text         string
		line, column int
	}{
		{"no value", qasm.Options{}, "the input 'theta' is given no value", 1, 13},
		{
			"no such input",
			qasm.Options{
				Inputs:   map[string]qasm.Input{"theta": qasm.Float(1), "phi": qasm.Float(2)},
				Includes: map[string]string{"a.inc": ""},
			},
			"the program has no input 'phi'", 0, 0,
		},
		{
			"no value in an input", qasm.Options{Inputs: map[string]qasm.Input{"theta": {}}},
			"the input 'theta' holds no value", 0, 0,
		},
		{
			"not a number", qasm.Options{Inputs: map[string]qasm.Input{"theta": qasm.Float(math.NaN())}},
			"a value of an input is not a number", 0, 0,
		},
		{
			"not an array of the dimensions",
			qasm.Options{Inputs: map[string]qasm.Input{"theta": qasm.Ints([]int64{1, 2, 3}, 2, 2)}},
			"has 3 values, which are not an array of the dimensions [2, 2]", 0, 0,
		},
		{
			"an empty array", qasm.Options{Inputs: map[string]qasm.Input{"theta": qasm.Floats(nil)}},
			"has 0 values, which are not an array of the dimensions [0]", 0, 0,
		},
		{
			"no file", qasm.Options{Inputs: map[string]qasm.Input{"theta": qasm.Float(1)}},
			"the file 'a.inc' is included and was not given", 1, 20,
		},
		{
			"bad file",
			qasm.Options{
				Inputs:   map[string]qasm.Input{"theta": qasm.Float(1)},
				Includes: map[string]string{"a.inc": "foo $0;"},
			},
			"in 'a.inc', line 1, column 1: there is no gate", 1, 20,
		},
	}
	for _, test := range cases {
		t.Run(test.name, func(t *testing.T) {
			_, err := convertToScheduleWith(program, test.options)

			var failure *rfqontrol.Error
			if !errors.As(err, &failure) {
				t.Fatalf("the error is %v", err)
			}
			if failure.Kind != rfqontrol.InvalidInput || !strings.Contains(failure.Message, test.text) {
				t.Errorf("kind %v, message %q", failure.Kind, failure.Message)
			}
			if failure.Line != test.line || failure.Column != test.column {
				t.Errorf("line %d, column %d", failure.Line, failure.Column)
			}
		})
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

	text, err := convertToSchedule(program)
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
	compiled, err := compileProgram(
		program, readFile(t, "device_config.yaml"), readFile(t, "hardware_config.json"), shots,
	)
	if err != nil {
		t.Fatal(err)
	}
	mapping := viewOf(t, compiled.Clusters["cluster0"]).Modules[4].Sequencers[0].AcqHardwareMapping
	if len(mapping) != 1 || mapping[0].AcqLabel != "c" {
		t.Errorf("the acquisitions are %+v", mapping)
	}
}

func TestACalibrationThatComputesItsPulsesCompilesAsTheOneWrittenOut(t *testing.T) {
	frames := `defcalgrammar "openpulse";
		cal { port q0_mw; frame q0_01 = newframe(q0_mw, 5.1e9, 0.0); }
		`
	computed := frames + `
		def get_amplitude(int turn) -> float { return 0.1 * turn; }
		defcal x $0 { play(q0_01, constant(0.2, 20ns)); }
		rz(pi / 2) $0;
		cal {
			set_phase(q0_01, pi / 4);
			set_scale(q0_01, 0.5);
			for int turn in [1:2] { play(q0_01, constant(2 * get_amplitude(turn), 20ns)); }
		}
		gate twice a { x a; x a; }
		inv @ twice $0;`
	// The device does rz(pi / 2) by a shift of the clock of -90 degrees. The scale of the frame
	// stays: the gates after it are played at half too.
	written := frames + `
		rz(pi / 2) $0;
		cal {
			shift_phase(q0_01, 3 * pi / 4);
			play(q0_01, constant(0.1, 20ns));
			play(q0_01, constant(0.2, 20ns));
			play(q0_01, constant(0.1, 20ns));
			play(q0_01, constant(0.1, 20ns));
		}`

	schedule, err := convertToSchedule(computed)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(schedule, `"name":"SetClockPhase","phase":45`) {
		t.Errorf("the phase is not set to 45 degrees in %s", schedule)
	}
	if count := strings.Count(schedule, `"name":"SquarePulse"`); count != 4 {
		t.Errorf("the schedule has %d pulses, not 4: %s", count, schedule)
	}

	device, hardware := readFile(t, "device_config.yaml"), readFile(t, "hardware_config.json")
	compiled, err := compileProgram(computed, device, hardware, shots)
	if err != nil {
		t.Fatal(err)
	}
	expected, err := compileProgram(written, device, hardware, shots)
	if err != nil {
		t.Fatal(err)
	}
	if !sameInstructions(t, compiled, expected) {
		t.Error("the calibration that computes compiles to other instructions than the one written out")
	}
}

func TestAProgramIsCompiledInOneCall(t *testing.T) {
	compiled, err := compileProgram(
		readFile(t, "program.qasm"), readFile(t, "device_config.yaml"),
		readFile(t, "hardware_config.json"), shots,
	)
	if err != nil {
		t.Fatal(err)
	}

	cluster := viewOf(t, compiled.Clusters["cluster0"])
	if cluster.Repetitions != shots {
		t.Errorf("repetitions %d", cluster.Repetitions)
	}
	mapping := cluster.Modules[4].Sequencers[0].AcqHardwareMapping
	if len(mapping) != 1 || mapping[0].AcqLabel != "c" || mapping[0].Protocol != qblox.ThresholdedIQIntegration {
		t.Errorf("the acquisitions are %+v", mapping)
	}
}

func TestAProgramPlaysOnWhatItMeasured(t *testing.T) {
	program := readFile(t, "feedback.qasm")
	text, err := convertToSchedule(program)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(text, `"name":"ConditionalOperation"`) ||
		strings.Count(text, `"feedback_trigger_label":"q0"`) != 2 {
		t.Errorf("the schedule is %s", text)
	}

	compiled, err := compileProgram(
		program, readFile(t, "device_config.yaml"), readFile(t, "hardware_config.json"), shots,
	)
	if err != nil {
		t.Fatal(err)
	}

	view := viewOf(t, compiled.Clusters["cluster0"])
	drive := view.Modules[2].Sequencers[0]
	readout := view.Modules[4].Sequencers[0]
	for _, line := range []string{"set_latch_en 1,4", "latch_rst", "set_cond 1,1,0,4", "set_cond 1,1,1,4", "set_cond 0,0,0,0"} {
		if strings.Count(drive.Sequence.Program, line) != 1 {
			t.Errorf("the program has not one %q:\n%s", line, drive.Sequence.Program)
		}
	}
	read := drive.Settings.ThresholdedAcqTriggerReadSettings
	if len(read) != 1 || read[1].ThresholdedAcqTriggerCount != 1 || read[1].ThresholdedAcqTriggerInvert {
		t.Errorf("the drive reads %+v", read)
	}
	address := readout.Settings.ThresholdedAcqTriggerWriteAddress
	if !readout.Settings.ThresholdedAcqTriggerWriteEn || address == nil || *address != 1 {
		t.Errorf("the readout sends to %v", address)
	}
	if drive.Settings.ThresholdedAcqTriggerWriteEn || len(readout.Settings.ThresholdedAcqTriggerReadSettings) != 0 {
		t.Errorf("the drive sends, or the readout reads: %+v, %+v", drive.Settings, readout.Settings)
	}

	// A bit that is 0 is played on, and an 'else' on what is left.
	inverted, err := convertToSchedule("qubit q; bit c; c = measure q; if (!c) x q; else y q;")
	if err != nil {
		t.Fatal(err)
	}
	for _, operator := range []string{`"feedback_trigger_operator":"nor"`, `"name":"Y"`} {
		if !strings.Contains(strings.ReplaceAll(inverted, " ", ""), operator) {
			t.Errorf("the schedule has no %s: %s", operator, inverted)
		}
	}

	_, err = convertToSchedule("qubit q; bit c; c = measure q; while (c) x q;")
	var rfqError *rfqontrol.Error
	if !errors.As(err, &rfqError) || rfqError.Kind.String() != "unsupported" ||
		!strings.Contains(rfqError.Message, "a cluster does not loop on a result") {
		t.Errorf("the error is %v", err)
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
		{"output", "qubit q;\noutput float t;", rfqontrol.InvalidInput, "the output 't' is given no value", 2, 14},
		{"no value", "qubit q; int n; rx(n) q;", rfqontrol.InvalidInput, "'n' has no value yet", 1, 20},
		// What the program asks of the device is found after it is converted: it has no place.
		{"no such element", "qubit[2] q; x q[1];", rfqontrol.InvalidInput, "'q1'", 0, 0},
		{"zero byte", "qubit q;\x00 x q;", rfqontrol.InvalidInput, "'program' holds a zero byte", 0, 0},
	}
	for _, test := range cases {
		t.Run(test.name, func(t *testing.T) {
			_, err := compileProgram(test.program, device, hardware, shots)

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
	for _, convert := range []func(string) (string, error){qasm.Parse, convertToSchedule} {
		text, err := convert("qubit q;\x00")
		if text != "" || !errors.Is(err, &rfqontrol.Error{Kind: rfqontrol.InvalidInput}) {
			t.Errorf("a zero byte gave %q and %v", text, err)
		}
		if _, err := convert("qubit q;\nh q"); err == nil || !strings.Contains(err.Error(), "line 2, column 4") {
			t.Errorf("a syntax error gave %v", err)
		}
	}
}

func TestAProgramCompiledAsLateAsPossibleDoesEachGateRightBeforeTheNextOnItsQubit(t *testing.T) {
	device, err := os.ReadFile("../../../tests/reference/devices/two_qubits.json")
	if err != nil {
		t.Fatal(err)
	}
	program := "bit[2] c; rx(pi) $1; reset $0; c[0] = measure $0; c[1] = measure $1;"
	converted, err := convertToSchedule(program)
	if err != nil {
		t.Fatal(err)
	}
	startOf := func(deviceText, name, port string) float64 {
		t.Helper()
		text, err := compileToDeviceTexts(converted, deviceText)
		if err != nil {
			t.Fatal(err)
		}
		var timed struct {
			Operations []struct {
				Name string  `json:"name"`
				Port string  `json:"port"`
				Time float64 `json:"time"`
			} `json:"operations"`
		}
		if err := json.Unmarshal([]byte(text), &timed); err != nil {
			t.Fatal(err)
		}
		for _, operation := range timed.Operations {
			if operation.Name == name && operation.Port == port {
				return math.Round(operation.Time * 1e9)
			}
		}
		t.Fatalf("no %s on %s in %s", name, port, text)
		return 0
	}
	late := strings.ReplaceAll(string(device), `"asap"`, `"alap"`)

	// The rx is not done at the start, beside the 200 µs reset of q0, but right before the
	// measurement of q1, which ends with that of q0.
	if start := startOf(string(device), "DRAGPulse", "q1:mw"); start != 0 {
		t.Errorf("as soon as possible the rx starts at %v ns", start)
	}
	if start := startOf(late, "DRAGPulse", "q1:mw"); start != 200_280 {
		t.Errorf("as late as possible the rx starts at %v ns", start)
	}
	if start := startOf(late, "SquarePulse", "q1:res"); start != 200_300 {
		t.Errorf("as late as possible the measurement of q1 starts at %v ns", start)
	}
}

func TestADurationOfAGateIsConvertedForADevice(t *testing.T) {
	program := "qubit q; bit c; output int n; delay[durationof({ x q; })] q; n = 1; c = measure q;"
	results := map[string]qblox.AcquisitionResult{"c": {
		Protocol: qblox.ThresholdedIQIntegration, BinMode: qblox.BinModeAppend,
		Repetitions: 1, Thresholded: []float64{0},
	}}
	device, err := schedule.ReadDeviceConfig("../../../crates/interface/rust/examples/data/device_config.yaml")
	if err != nil {
		t.Fatalf("ReadDeviceConfig: %v", err)
	}
	given := qasm.Options{Device: device}

	if _, err := qasm.ConvertToScheduleWith(program, given); err != nil {
		t.Fatalf("ConvertToScheduleWith: %v", err)
	}
	outputs, err := qblox.ComputeOutputs(program, results, 1, given)
	if err != nil {
		t.Fatalf("ComputeOutputs: %v", err)
	}
	if !reflect.DeepEqual(outputs["n"].Ints, []int64{1}) {
		t.Errorf("outputs %+v", outputs)
	}

	var refused *rfqontrol.Error
	_, err = qasm.ConvertToSchedule(program)
	if !errors.As(err, &refused) || refused.Kind != rfqontrol.Unsupported {
		t.Errorf("converted without the device: %v", err)
	}
	_, err = qblox.ComputeOutputs(program, results, 1, qasm.Options{})
	if !errors.As(err, &refused) || refused.Kind != rfqontrol.Unsupported {
		t.Errorf("outputs without the device: %v", err)
	}
}

func TestAProgramThatWritesOutTooMuchIsRefused(t *testing.T) {
	program := `OPENQASM 3.0; include "stdgates.inc"; qubit q; x q; x q; x q;`

	_, err := convertToScheduleWith(program, qasm.Options{MaxOperations: 2})

	var failure *rfqontrol.Error
	if !errors.As(err, &failure) || failure.Kind != rfqontrol.Unsupported {
		t.Errorf("more than the operations allowed fails with %v", err)
	}
}

func TestAProgramSaysWhatItDeclares(t *testing.T) {
	program := `include "a.inc"; qubit[100000000] q; x $3;`

	summary, err := qasm.Inspect(program, qasm.Options{Includes: map[string]string{"a.inc": "bit[2] c;"}})

	if err != nil {
		t.Fatal(err)
	}
	if len(summary.QubitRegisters) != 1 || summary.QubitRegisters[0].Size != 100000000 ||
		len(summary.BitRegisters) != 1 || summary.BitRegisters[0].Name != "c" ||
		summary.HighestHardwareQubit == nil || *summary.HighestHardwareQubit != 3 {
		t.Errorf("the summary is %+v", summary)
	}
}

func TestARefusalSaysWhatItIsAboutInParts(t *testing.T) {
	_, err := convertToSchedule(`include "stdgates.inc"; qubit q; rx q;`)

	var failure *rfqontrol.Error
	if !errors.As(err, &failure) || failure.Detail == nil {
		t.Fatalf("a gate without its angle fails with %v", err)
	}
	detail := failure.Detail
	if detail.Kind != "gate_arity" || detail.Gate != "rx" || detail.TakesArguments != 1 ||
		detail.GivenArguments != 0 {
		t.Errorf("the detail is %+v", detail)
	}
}
