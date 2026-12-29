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

package schedule_test

import (
	"testing"

	"github.com/qrace-org/qrace/qrace-control/bindings/go/schedule"
)

// The schedules of bindings/python/tests/test_golden_schedules.py are written there.
const goldenFolder = "../../fixtures/"

const (
	port    = "q0:res"
	clock   = "q0.ro"
	mw      = "q0:mw"
	drive   = "q0.01"
	digital = "q0:switch"
	marker  = "q0.digital"
)

func pointTo[T any](value T) *T { return &value }

func TestEveryOperationHasTheArgumentsOfThePythonWrapper(t *testing.T) {
	requireGolden(t, "operations_required.json", buildRequired(t))
	requireGolden(t, "operations_full.json", buildFull(t))
}

func requireGolden(t *testing.T, file string, built *schedule.Builder) {
	t.Helper()
	golden, err := schedule.ReadSchedule(goldenFolder + file)
	if err != nil {
		t.Fatal(err)
	}
	goldenText, err := golden.JSON()
	if err != nil {
		t.Fatal(err)
	}
	if builtText, err := finish(t, built).JSON(); err != nil || builtText != goldenText {
		t.Fatalf("%s: built %s, golden %s (%v)", file, builtText, goldenText, err)
	}
}

func finish(t *testing.T, builder *schedule.Builder) schedule.Schedule {
	t.Helper()
	built, err := builder.Build()
	if err != nil {
		t.Fatal(err)
	}
	return built
}

func makeRequiredGates() []schedule.Spec {
	q0 := "q0"
	return []schedule.Spec{
		schedule.X{Qubit: q0}, schedule.Y{Qubit: q0}, schedule.X90{Qubit: q0},
		schedule.Y90{Qubit: q0}, schedule.Z{Qubit: q0}, schedule.Z90{Qubit: q0},
		schedule.S{Qubit: q0}, schedule.SDagger{Qubit: q0}, schedule.T{Qubit: q0},
		schedule.TDagger{Qubit: q0},
		schedule.H{Qubits: []string{q0}},
		schedule.Reset{Qubits: []string{q0, "q1"}},
		schedule.CZ{Control: q0, Target: "q1"},
		schedule.CNOT{Control: q0, Target: "q1"},
		schedule.Rxy{Theta: 90, Phi: 30, Qubit: q0},
		schedule.Rz{Theta: 90, Qubit: q0},
		schedule.Measure{Qubits: []string{q0}},
		schedule.ConditionalReset{Qubit: q0},
		schedule.IdlePulse{Duration: 1e-9},
	}
}

func makeRequiredPulses(bare schedule.Spec) []schedule.Spec {
	return []schedule.Spec{
		bare,
		schedule.DRAGPulse{Amplitude: 0.5, Beta: 0.1, Duration: 2e-8, Port: port, Clock: clock},
		schedule.GaussPulse{Amplitude: 0.5, Duration: 2e-8, Port: mw},
		schedule.RampPulse{Amplitude: 0.5, Duration: 2e-8, Port: mw},
		schedule.SoftSquarePulse{Amplitude: 0.5, Duration: 2e-8, Port: mw},
		schedule.NumericalPulse{Samples: []complex128{0, 1i}, TSamples: []float64{0, 1e-9}, Port: mw},
		schedule.VoltageOffset{OffsetPathI: 0.1, OffsetPathQ: 0.2, Port: mw},
		schedule.ShiftClockPhase{PhaseShift: 90, Clock: clock},
		schedule.SetClockPhase{Phase: 90, Clock: clock},
		schedule.ResetClockPhase{Clock: clock},
		schedule.SetClockFrequency{Clock: clock},
		schedule.ReadClockPhase{Clock: clock, Reading: "a"},
		schedule.ShiftClockPhaseByReadings{
			PhaseShift: 1, Clock: clock, Readings: map[string]float64{"a": 2},
		},
		schedule.SetClockPhaseByReadings{
			Phase: 1, Clock: clock, Readings: map[string]float64{"a": 2},
		},
		schedule.StretchDelay{Duration: 1e-9, Stretches: map[string]float64{"a": 2}},
		schedule.Synchronize{},
		schedule.IQIntegration{Port: port, Clock: clock, AcqLabel: "iq"},
		schedule.ThresholdedIQIntegration{
			Port: port, Clock: clock, Duration: 1e-6, AcqLabel: "thresholded",
		},
		schedule.Trace{Duration: 1e-6, Port: port, Clock: clock, AcqLabel: "trace"},
		schedule.TriggerCount{Port: port, Clock: clock, Duration: 1e-6, AcqLabel: "count"},
		schedule.TriggerCountDistribution{
			Port: port, Clock: clock, Duration: 1e-6, AcqLabel: "distribution",
		},
		schedule.ThresholdedTriggerCount{
			Port: port, Clock: clock, Duration: 1e-6, Threshold: 2,
			FeedbackTriggerCondition: schedule.GreaterThanEqualTo, AcqLabel: "many",
		},
		schedule.Timetag{Duration: 1e-6, Port: digital, AcqLabel: "tag"},
		schedule.TimetagTrace{Duration: 1e-6, Port: digital, AcqLabel: "tags"},
		schedule.MarkerPulse{Duration: 1e-6, Port: digital},
		schedule.Timestamp{Port: digital},
		schedule.LoopOperation{Body: bare, Repetitions: 3},
		schedule.LoopOperation{
			Body: schedule.SteppedOperation{Operation: bare, Step: 0.05}, Repetitions: 2,
		},
		schedule.ConditionalOperation{Body: bare, FeedbackTriggerLabels: []string{"m0"}},
	}
}

func buildRequired(t *testing.T) *schedule.Builder {
	t.Helper()
	bare := schedule.SquarePulse{Amplitude: 0.5, Duration: 2e-8, Port: mw}
	inner := newBuilder(t, "", 1)
	add(t, inner, bare)
	builder := newBuilder(t, "", 1)
	add(t, builder, makeRequiredGates()...)
	add(t, builder, makeRequiredPulses(bare)...)
	add(t, builder, finish(t, inner))
	return builder
}

func makeDrivePulse(amplitude complex128) schedule.SquarePulse {
	return schedule.SquarePulse{
		Amplitude: amplitude, Duration: 2e-8, Port: mw, Clock: drive, Phase: 45,
	}
}

// placePulses adds a pulse three times, with every field that places one.
func placePulses(t *testing.T, builder *schedule.Builder, pulse schedule.Spec) {
	t.Helper()
	placements := []schedule.Placement{
		{Label: "first"},
		{
			Label: "second", RelTime: 1e-7, RefOp: "first",
			RefPt: schedule.Start, RefPtNew: schedule.Center,
		},
		{TimingConstraints: []schedule.TimingConstraint{{
			RelTime: 2e-7, RefSchedulable: "first",
			RefPt: schedule.Center, RefPtNew: schedule.End,
		}}},
	}
	for _, placement := range placements {
		if err := builder.AddAt(pulse, placement); err != nil {
			t.Fatal(err)
		}
	}
}

func makeFullGates() []schedule.Spec {
	overrides := schedule.Overrides{"amp180": schedule.OverrideNumber(0.4)}
	one := schedule.QubitGate{Qubit: "q0", Overrides: overrides}
	both := []string{"q0", "q1"}
	pair := schedule.TwoQubitGate{Control: "q0", Target: "q1", Overrides: overrides}
	return []schedule.Spec{
		schedule.X(one), schedule.Y(one), schedule.X90(one), schedule.Y90(one), schedule.Z(one),
		schedule.Z90(one), schedule.S(one), schedule.SDagger(one), schedule.T(one),
		schedule.TDagger(one),
		schedule.H{Qubits: []string{"q0"}, Overrides: overrides},
		schedule.Reset{Qubits: both, Overrides: overrides},
		schedule.CZ(pair), schedule.CNOT(pair),
		schedule.Rxy{Theta: 90, Phi: 30, Qubit: "q0", Overrides: overrides},
		schedule.Rz{Theta: 90, Qubit: "q0", Overrides: overrides},
		schedule.Measure{
			Qubits: both, AcqLabel: "measured", AcqProtocol: "ThresholdedIQIntegration",
			AverageSegmentRepetitions: pointTo(false), FeedbackTriggerLabel: "m0",
			Overrides: schedule.Overrides{
				"reset_clock_phase": schedule.OverrideFlag(false),
				"acq_weight_type":   schedule.OverrideText("SSB"),
			},
		},
		schedule.ConditionalReset{
			Qubit: "q0", AcqLabel: "reset", AverageSegmentRepetitions: pointTo(false),
		},
		schedule.IdlePulse{Duration: 1e-9},
	}
}

func makeFullPulses(both, realOnly schedule.Spec) []schedule.Spec {
	sigma := pointTo(4e-9)
	readings := map[string]float64{"a": 2, "b": 3}
	return []schedule.Spec{
		both,
		schedule.DRAGPulse{
			Amplitude: 0.7, Beta: 0.1, Duration: 4e-8, Port: mw, Clock: drive,
			Sigma: sigma, Phase: 45,
		},
		schedule.GaussPulse{
			Amplitude: 0.7, Duration: 4e-8, Port: mw, Clock: drive, Sigma: sigma, Phase: 45,
		},
		schedule.RampPulse{Amplitude: 0.7, Duration: 4e-8, Port: mw, Clock: drive, Phase: 45},
		schedule.SoftSquarePulse{Amplitude: 0.7, Duration: 4e-8, Port: mw, Clock: drive, Phase: 45},
		schedule.NumericalPulse{
			Samples: []complex128{0, 1i}, TSamples: []float64{0, 1e-9}, Port: mw, Clock: drive,
			Amplitude: pointTo(complex(0.7, 0)), Interpolation: schedule.InterpolationCubic,
			Phase: 45,
		},
		schedule.VoltageOffset{OffsetPathI: 0.1, OffsetPathQ: 0.2, Port: mw, Clock: drive},
		schedule.ShiftClockPhase{PhaseShift: 90, Clock: clock},
		schedule.SetClockPhase{Phase: 90, Clock: clock},
		schedule.ResetClockPhase{Clock: clock},
		schedule.SetClockFrequency{Clock: clock, Frequency: pointTo(7e9)},
		schedule.ReadClockPhase{Clock: clock, Reading: "a"},
		schedule.ShiftClockPhaseByReadings{PhaseShift: 1, Clock: clock, Readings: readings},
		schedule.SetClockPhaseByReadings{Phase: 1, Clock: clock, Readings: readings},
		schedule.StretchDelay{Duration: 1e-9, Stretches: readings},
		schedule.Synchronize{},
		schedule.IQIntegration{
			Port: port, Clock: clock, AcqLabel: "iq", Duration: pointTo(1e-6),
			WeightsA: []float64{0.5, 1}, WeightsB: []float64{0.25, 0.75},
			AverageSegmentRepetitions: pointTo(false),
		},
		schedule.ThresholdedIQIntegration{
			Port: port, Clock: clock, Duration: 1e-6, AcqLabel: "thresholded",
			AcqRotation: 30, AcqThreshold: 0.5, AverageSegmentRepetitions: pointTo(false),
			FeedbackTriggerLabel: "m1",
		},
		schedule.Trace{Duration: 1e-6, Port: port, Clock: clock, AcqLabel: "trace"},
		schedule.TriggerCount{
			Port: port, Clock: clock, Duration: 1e-6, AcqLabel: "count",
			AverageSegmentRepetitions: pointTo(false), FineStartDelay: 1e-9, FineEndDelay: 2e-9,
		},
		schedule.TriggerCountDistribution{
			Port: port, Clock: clock, Duration: 1e-6, AcqLabel: "distribution",
			FineStartDelay: 1e-9, FineEndDelay: 2e-9,
		},
		schedule.ThresholdedTriggerCount{
			Port: port, Clock: clock, Duration: 1e-6, Threshold: 2,
			FeedbackTriggerCondition: schedule.LessThan, AcqLabel: "many",
			AverageSegmentRepetitions: pointTo(false), FeedbackTriggerLabel: "m2",
		},
		schedule.Timetag{
			Duration: 1e-6, Port: digital, Clock: marker, AcqLabel: "tag",
			AverageSegmentRepetitions: pointTo(false), TimeSource: schedule.SourceLast,
			TimeRef: schedule.RefPort, TimeRefPort: "q1:switch",
			FineStartDelay: 1e-9, FineEndDelay: 2e-9,
		},
		schedule.TimetagTrace{
			Duration: 1e-6, Port: digital, Clock: marker, AcqLabel: "tags",
			TimeRef: schedule.RefPort, TimeRefPort: "q1:switch",
			FineStartDelay: 1e-9, FineEndDelay: 2e-9,
		},
		schedule.MarkerPulse{
			Duration: 1e-6, Port: digital, Clock: marker,
			FineStartDelay: 1e-9, FineEndDelay: 2e-9,
		},
		schedule.Timestamp{Port: digital, Clock: marker},
		schedule.LoopOperation{Body: both, Repetitions: 3, Strategy: schedule.Unrolled},
		schedule.LoopOperation{
			Body: schedule.SteppedOperation{Operation: realOnly, Step: 0.05}, Repetitions: 2,
		},
		schedule.ConditionalOperation{
			Body: both, FeedbackTriggerLabels: []string{"m0", "m1"}, Operator: schedule.TriggerAnd,
		},
	}
}

func buildFull(t *testing.T) *schedule.Builder {
	t.Helper()
	both := makeDrivePulse(0.1 + 0.2i)
	// Only the amplitude of a real pulse steps.
	realOnly := makeDrivePulse(0.1)
	builder := newBuilder(t, "every operation", 2)
	for name, frequency := range map[string]float64{drive: 5.1e9, clock: 7e9} {
		if err := builder.SetClock(name, frequency); err != nil {
			t.Fatal(err)
		}
	}
	if err := builder.SetDuration(1e-3); err != nil {
		t.Fatal(err)
	}
	placePulses(t, builder, both)
	inner := newBuilder(t, "inner", 2)
	add(t, inner, both)
	add(t, builder, makeFullGates()...)
	add(t, builder, makeFullPulses(both, realOnly)...)
	add(t, builder, finish(t, inner))
	return builder
}
