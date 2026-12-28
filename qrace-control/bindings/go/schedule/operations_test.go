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
	"fmt"
	"strings"
	"sync"
	"testing"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

func newBuilder(t *testing.T, name string, repetitions uint32) *schedule.Builder {
	t.Helper()
	builder, err := schedule.NewBuilder(name, repetitions)
	if err != nil {
		t.Fatal(err)
	}
	return builder
}

func add(t *testing.T, builder *schedule.Builder, specs ...schedule.Spec) {
	t.Helper()
	for _, spec := range specs {
		if err := builder.Add(spec); err != nil {
			t.Fatal(err)
		}
	}
}

func build(t *testing.T, builder *schedule.Builder) map[string]any {
	t.Helper()
	built, err := builder.Build()
	if err != nil {
		t.Fatal(err)
	}
	text, err := built.JSON()
	if err != nil {
		t.Fatal(err)
	}
	var written map[string]any
	if err := json.Unmarshal([]byte(text), &written); err != nil {
		t.Fatal(err)
	}
	return written
}

func requireFailure(t *testing.T, err error, expected string) {
	t.Helper()
	requireKind(t, err, rfqontrol.InvalidInput)
	if !strings.Contains(err.Error(), expected) {
		t.Fatalf("%q does not say %q", err, expected)
	}
}

func TestABuiltScheduleIsTheOneReadFromJSON(t *testing.T) {
	builder := newBuilder(t, "superpose and read out q0", 1024)
	add(t, builder,
		schedule.Reset{Qubits: []string{"q0"}},
		schedule.H{Qubits: []string{"q0"}},
		schedule.Rz{Theta: 90, Qubit: "q0"},
		schedule.X90{Qubit: "q0"},
		schedule.Measure{Qubits: []string{"q0"}, AcqLabel: "q0"},
	)
	built, err := builder.Build()
	if err != nil {
		t.Fatal(err)
	}
	read, err := schedule.ParseSchedule(readFile(t, "gates.json"), rfqontrol.JSON)
	if err != nil {
		t.Fatal(err)
	}
	builtText, _ := built.JSON()
	readText, _ := read.JSON()
	if builtText != readText {
		t.Fatalf("built %s, read %s", builtText, readText)
	}

	device, err := schedule.ReadDeviceConfig(dataFolder + "device_config.yaml")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := schedule.CompileToDevice(built, device); err != nil {
		t.Fatal(err)
	}
}

func TestOperationsArePlacedAndTheirLabelsCheckedWhenBuilt(t *testing.T) {
	builder := newBuilder(t, "placed", 1)
	if err := builder.SetClock("q0.01", 5e9); err != nil {
		t.Fatal(err)
	}
	first := schedule.Placement{Label: "first"}
	if err := builder.AddAt(schedule.X{Qubit: "q0"}, first); err != nil {
		t.Fatal(err)
	}
	requireFailure(t, builder.AddAt(schedule.Y{Qubit: "q0"}, first), "label 'first' already")
	placed := schedule.Placement{
		RelTime: 2e-8, RefOp: "first", RefPt: schedule.Start, RefPtNew: schedule.End,
		TimingConstraints: []schedule.TimingConstraint{{RelTime: 1e-7}},
	}
	if err := builder.AddAt(schedule.Y{Qubit: "q0"}, placed); err != nil {
		t.Fatal(err)
	}
	written := build(t, builder)
	operations := written["operations"].([]any)
	second := operations[1].(map[string]any)
	if second["ref_op"] != "first" || second["ref_pt"] != "start" || second["ref_pt_new"] != "end" {
		t.Fatalf("the second operation is %v", second)
	}
	if written["clocks"].(map[string]any)["q0.01"] != 5e9 {
		t.Fatalf("the clocks are %v", written["clocks"])
	}

	if err := builder.AddAt(schedule.Z{Qubit: "q0"}, schedule.Placement{RefOp: "later"}); err != nil {
		t.Fatal(err)
	}
	_, err := builder.Build()
	requireFailure(t, err, "'later'")
	requireFailure(t, builder.AddAt(schedule.Z{Qubit: "q0"}, schedule.Placement{RefPt: 7}), "'ref_pt' is 7")
}

func TestAnOperationThatCannotBeIsRefused(t *testing.T) {
	cases := []struct {
		name     string
		spec     schedule.Spec
		expected string
	}{
		{"nil", nil, "nil"},
		{"zero operation", schedule.Operation{}, "zero schedule.Operation"},
		{"zero schedule", schedule.Schedule{}, "zero"},
		{"no qubit", schedule.X{}, "empty name"},
		{"same qubit twice", schedule.CZ{Control: "q0", Target: "q0"}, "'q0' twice"},
		{"negative duration", schedule.IdlePulse{Duration: -1e-9}, "zero or more"},
		{"no port", schedule.SquarePulse{Amplitude: 0.5, Duration: 2e-8}, "empty 'port'"},
		{"no clock", schedule.DRAGPulse{Amplitude: 0.5, Duration: 2e-8, Port: "q0:mw"}, "empty 'clock'"},
		{"samples without times", schedule.NumericalPulse{Samples: []complex128{1}, Port: "q0:mw"}, "each sample has a time"},
		{"zero override", schedule.X{Qubit: "q0", Overrides: schedule.Overrides{"amp180": {}}}, "no kind"},
		{"unknown enum", schedule.Timetag{Duration: 1e-6, Port: "q0:in", AcqLabel: "t", TimeSource: 9}, "'time_source' is 9"},
		{"loop of none", schedule.LoopOperation{Repetitions: 2}, "nil"},
		{"step of a gate", schedule.SteppedOperation{Operation: schedule.X{Qubit: "q0"}, Step: 0.1}, "a pulse operation"},
		{"loop done never", schedule.LoopOperation{Body: schedule.X{Qubit: "q0"}}, "at least once"},
		{"text with a zero byte", schedule.X{Qubit: "q\x000"}, "q"},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			_, err := schedule.NewOperation(c.spec)
			requireFailure(t, err, c.expected)
		})
	}
	var zero schedule.Builder
	requireFailure(t, zero.Add(schedule.X{Qubit: "q0"}), "zero schedule.Builder")
}

func TestOperationsNestAndAreReused(t *testing.T) {
	pulse, err := schedule.NewOperation(schedule.SquarePulse{Amplitude: 0.5i, Duration: 2e-8, Port: "q0:mw"})
	if err != nil {
		t.Fatal(err)
	}
	inner := newBuilder(t, "inner", 1)
	add(t, inner, pulse, schedule.X{Qubit: "q0", Overrides: schedule.Overrides{"amp180": schedule.OverrideNumber(0.3)}})
	innerSchedule, err := inner.Build()
	if err != nil {
		t.Fatal(err)
	}
	outer := newBuilder(t, "outer", 2)
	add(t, outer,
		schedule.LoopOperation{
			Body:        schedule.ConditionalOperation{Body: pulse, FeedbackTriggerLabels: []string{"m0"}},
			Repetitions: 3, Strategy: schedule.Realtime,
		},
		innerSchedule,
		pulse,
	)
	written := build(t, outer)
	operations := written["operations"].([]any)
	loop := operations[0].(map[string]any)
	body := loop["body"].(map[string]any)
	if loop["name"] != "LoopOperation" || loop["strategy"] != "realtime" || body["name"] != "ConditionalOperation" {
		t.Fatalf("the loop is %v", loop)
	}
	if body["body"].(map[string]any)["clock"] != "cl0.baseband" {
		t.Fatalf("the pulse is %v", body["body"])
	}
	nested := operations[1].(map[string]any)
	if nested["name"] != "Schedule" || nested["schedule"].(map[string]any)["name"] != "inner" {
		t.Fatalf("the nested schedule is %v", nested)
	}
}

func TestASteppedOperationIsInALoop(t *testing.T) {
	pulse := schedule.SquarePulse{Amplitude: 0.1, Duration: 2e-8, Port: "q0:mw", Clock: "q0.01"}
	builder := newBuilder(t, "sweep", 1)
	add(t, builder, schedule.LoopOperation{
		Body:        schedule.SteppedOperation{Operation: pulse, Step: 0.05},
		Repetitions: 4, Strategy: schedule.Realtime,
	})
	loop := build(t, builder)["operations"].([]any)[0].(map[string]any)
	body := loop["body"].(map[string]any)
	if body["name"] != "SteppedOperation" || body["step"] != 0.05 {
		t.Fatalf("the loop is %v", loop)
	}
}

func TestABuilderIsUsedByGoroutinesAtOnce(t *testing.T) {
	builder := newBuilder(t, "", 1)
	var group sync.WaitGroup
	for range 8 {
		group.Add(1)
		go func() {
			defer group.Done()
			if err := builder.Add(schedule.X{Qubit: "q0"}); err != nil {
				t.Error(err)
			}
		}()
	}
	group.Wait()
	if count := len(build(t, builder)["operations"].([]any)); count != 8 {
		t.Fatalf("%d operations", count)
	}
}

func ExampleBuilder() {
	builder, err := schedule.NewBuilder("ramsey", 1024)
	if err != nil {
		panic(err)
	}
	steps := []struct {
		spec      schedule.Spec
		placement schedule.Placement
	}{
		{schedule.Reset{Qubits: []string{"q0"}}, schedule.Placement{}},
		{schedule.H{Qubits: []string{"q0"}}, schedule.Placement{Label: "h"}},
		{schedule.SquarePulse{Amplitude: 0.25, Duration: 20e-9, Port: "q0:mw"},
			schedule.Placement{RelTime: 40e-9, RefOp: "h", RefPt: schedule.End}},
		{schedule.LoopOperation{Body: schedule.X{Qubit: "q0"}, Repetitions: 4}, schedule.Placement{}},
		{schedule.Measure{Qubits: []string{"q0"}, AcqLabel: "m0"}, schedule.Placement{}},
	}
	for _, step := range steps {
		if err := builder.AddAt(step.spec, step.placement); err != nil {
			panic(err)
		}
	}
	ramsey, err := builder.Build()
	if err != nil {
		panic(err)
	}
	device, err := schedule.ReadDeviceConfig(dataFolder + "device_config.yaml")
	if err != nil {
		panic(err)
	}
	_, err = schedule.CompileToDevice(ramsey, device)
	fmt.Println(err)
	// Output: <nil>
}

func TestWhatIsLeftForCompilingIsBuilt(t *testing.T) {
	builder, err := schedule.NewBuilder("", 1)
	if err != nil {
		t.Fatal(err)
	}
	for _, operation := range []schedule.Spec{
		schedule.StretchDelay{Duration: 20e-9, Stretches: map[string]float64{"a": 2}},
		schedule.Synchronize{},
		schedule.ReadClockPhase{Clock: "q0.01", Reading: "r"},
		schedule.ShiftClockPhaseByReadings{
			PhaseShift: 90, Clock: "q0.01", Readings: map[string]float64{"r": 0.5},
		},
		schedule.SetClockPhaseByReadings{Clock: "q0.01", Readings: map[string]float64{"r": 1}},
	} {
		if err := builder.Add(operation); err != nil {
			t.Fatal(err)
		}
	}
	if _, err := builder.Build(); err != nil {
		t.Fatal(err)
	}
}
