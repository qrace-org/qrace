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

package schedule_test

import (
	"encoding/json"
	"errors"
	"math"
	"os"
	"reflect"
	"strings"
	"testing"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

const dataFolder = "../../../crates/rfqontrol/examples/data/"

type timedSchedule struct {
	Name        string             `json:"name"`
	Repetitions uint32             `json:"repetitions"`
	Clocks      map[string]float64 `json:"clocks"`
	Operations  []struct {
		Time      float64  `json:"time"`
		Name      string   `json:"name"`
		Amplitude any      `json:"amplitude"`
		Phase     *float64 `json:"phase"`
		AcqLabel  string   `json:"acq_label"`
	} `json:"operations"`
}

func readFile(t *testing.T, name string) string {
	t.Helper()
	text, err := os.ReadFile(dataFolder + name)
	if err != nil {
		t.Fatal(err)
	}
	return string(text)
}

func TestGatesCompileToATimedSchedule(t *testing.T) {
	text, err := schedule.CompileToDevice(readFile(t, "gates.json"), readFile(t, "device_config.yaml"))
	if err != nil {
		t.Fatal(err)
	}

	var timed timedSchedule
	if err := json.Unmarshal([]byte(text), &timed); err != nil {
		t.Fatal(err)
	}
	if timed.Repetitions != 1024 || timed.Clocks["q0.01"] != 5.1e9 || timed.Clocks["q0.ro"] != 7.2e9 {
		t.Errorf("repetitions %d, clocks %v", timed.Repetitions, timed.Clocks)
	}
	names := make([]string, 0, len(timed.Operations))
	for _, operation := range timed.Operations {
		names = append(names, operation.Name)
	}
	expected := "IdlePulse ShiftClockPhase DRAGPulse ShiftClockPhase DRAGPulse ResetClockPhase SquarePulse IQIntegration"
	if strings.Join(names, " ") != expected {
		t.Errorf("operations %v", names)
	}
	hadamard := timed.Operations[2]
	if hadamard.Time != 2e-4 || hadamard.Amplitude != 0.125 || *hadamard.Phase != 90 {
		t.Errorf("the Y90 of the H is %+v", hadamard)
	}
	if label := timed.Operations[7].AcqLabel; label != "q0" {
		t.Errorf("the acquisition is under %q", label)
	}
}

func TestALoopIsWrittenOutAndAlapEndsEachOperationAtTheNext(t *testing.T) {
	looped := `{"operations": [
		{"name": "X", "qubit": "q0", "rel_time": -1e-8},
		{"name": "LoopOperation", "repetitions": 3, "body": {"name": "Schedule", "schedule": {"operations": [
			{"name": "X90", "qubit": "q0"}, {"name": "IdlePulse", "duration": 2e-8}]}}}]}`
	device := readFile(t, "device_config.yaml")
	cases := map[string][]float64{
		device: {0, 20, 40, 60, 80, 100, 120},
		strings.ReplaceAll(device, "asap", "alap"): {0, 30, 50, 70, 90, 110, 130},
	}
	for device, expected := range cases {
		text, err := schedule.CompileToDevice(looped, device)
		if err != nil {
			t.Fatal(err)
		}
		var timed timedSchedule
		if err := json.Unmarshal([]byte(text), &timed); err != nil {
			t.Fatal(err)
		}
		times := make([]float64, 0, len(timed.Operations))
		for _, operation := range timed.Operations {
			times = append(times, math.Round(operation.Time*1e9))
		}
		if !reflect.DeepEqual(times, expected) {
			t.Errorf("times %v, not %v", times, expected)
		}
	}
}

func TestALoopTheInstrumentRunsIsOneOperationAndALoopOfTheProgram(t *testing.T) {
	looped := `{"operations": [
		{"name": "LoopOperation", "repetitions": 50, "strategy": "realtime", "body": {"name": "Schedule",
		 "schedule": {"operations": [{"name": "X90", "qubit": "q0"}, {"name": "IdlePulse", "duration": 2e-8}]}}},
		{"name": "X", "qubit": "q0"}]}`

	text, err := schedule.CompileToDevice(looped, readFile(t, "device_config.yaml"))
	if err != nil {
		t.Fatal(err)
	}
	compiled, err := qblox.Compile(text, readFile(t, "hardware_config.json"))
	if err != nil {
		t.Fatal(err)
	}

	var timed timedSchedule
	if err := json.Unmarshal([]byte(text), &timed); err != nil {
		t.Fatal(err)
	}
	if len(timed.Operations) != 2 || timed.Operations[0].Name != "LoopOperation" {
		t.Fatalf("the operations are %+v", timed.Operations)
	}
	// The X after the loop is after all fifty passes of 40 ns.
	if after := math.Round(timed.Operations[1].Time * 1e9); after != 2000 {
		t.Errorf("the X is at %v ns", after)
	}
	program := compiled.Clusters["cluster0"].Modules[2].Sequencers[0].Sequence.Program
	if !strings.Contains(program, "move 50,R2") || strings.Count(program, "\n play ") != 2 {
		t.Errorf("the program is:\n%s", program)
	}

	unknown := strings.Replace(looped, "realtime", "sometimes", 1)
	_, err = schedule.CompileToDevice(unknown, readFile(t, "device_config.yaml"))
	var failure *rfqontrol.Error
	if !errors.As(err, &failure) || failure.Kind != rfqontrol.InvalidInput ||
		!strings.Contains(failure.Message, "sometimes") {
		t.Errorf("an unknown strategy gave %v", err)
	}
}

func TestATimedScheduleOfGatesCompilesForACluster(t *testing.T) {
	timed, err := schedule.CompileToDevice(readFile(t, "gates.json"), readFile(t, "device_config.yaml"))
	if err != nil {
		t.Fatal(err)
	}

	compiled, err := qblox.Compile(timed, readFile(t, "hardware_config.json"))
	if err != nil {
		t.Fatal(err)
	}

	program := compiled.Clusters["cluster0"].Modules[4].Sequencers[0].Sequence.Program
	if !strings.Contains(program, "acquire") {
		t.Errorf("the readout module's program does not acquire:\n%s", program)
	}
}

func TestWhatCannotBeCompiledSaysWhy(t *testing.T) {
	gates, device := readFile(t, "gates.json"), readFile(t, "device_config.yaml")
	cases := []struct {
		name, schedule, device string
		kind                   rfqontrol.ErrorKind
		text                   string
	}{
		{"unknown qubit", strings.ReplaceAll(gates, `"qubit": "q0"`, `"qubit": "q9"`), device, rfqontrol.InvalidInput, "'q9'"},
		{"unknown operation", strings.ReplaceAll(gates, "X90", "X91"), device, rfqontrol.InvalidInput, "X91"},
		{"value not set", gates, strings.ReplaceAll(device, "amp180: 0.25", "amp180: .nan"), rfqontrol.InvalidInput, "rxy.amp180"},
		{"protocol not done", strings.ReplaceAll(gates, `"acq_label"`, `"acq_protocol": "LongTimeTrace", "acq_label"`), device, rfqontrol.Unsupported, "LongTimeTrace"},
		{"not a device", gates, "elements: [", rfqontrol.InvalidInput, "device configuration"},
		{"zero byte in the schedule", gates + "\x00", device, rfqontrol.InvalidInput, "scheduleJSON"},
		{"zero byte in the device", gates, device + "\x00", rfqontrol.InvalidInput, "deviceConfig"},
	}
	for _, test := range cases {
		t.Run(test.name, func(t *testing.T) {
			text, err := schedule.CompileToDevice(test.schedule, test.device)

			var failure *rfqontrol.Error
			if !errors.As(err, &failure) {
				t.Fatalf("got %q and the error %v", text, err)
			}
			if failure.Kind != test.kind || !strings.Contains(failure.Message, test.text) {
				t.Errorf("kind %v, message %q", failure.Kind, failure.Message)
			}
			if text != "" {
				t.Errorf("a failure returned %q", text)
			}
		})
	}
}
