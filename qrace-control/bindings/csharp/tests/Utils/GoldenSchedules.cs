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

using System.Numerics;

namespace Qrace.Control.Tests.Utils;

/// <summary>
/// The schedules of <c>bindings/python/tests/test_golden_schedules.py</c>, whose JSON is in
/// <c>bindings/fixtures</c>.
/// </summary>
internal static class GoldenSchedules
{
    private const string Port = "q0:res";
    private const string Clock = "q0.ro";
    private const string Mw = "q0:mw";
    private const string Drive = "q0.01";
    private const string Digital = "q0:switch";
    private const string Marker = "q0.digital";

    internal static Schedule BuildRequired()
    {
        var bare = Operation.SquarePulse(0.5, 2e-8, Mw);
        using var inner = new ScheduleBuilder();
        inner.Add(bare);
        using var schedule = inner.Build();
        using var builder = new ScheduleBuilder();
        foreach (var operation in MakeRequiredGates().Concat(MakeRequiredPulses(bare)))
        {
            builder.Add(operation);
        }
        builder.Add(Operation.Subschedule(schedule));
        return builder.Build();
    }

    internal static Schedule BuildFull()
    {
        var both = MakeDrivePulse(new Complex(0.1, 0.2));
        // Only the amplitude of a real pulse steps.
        var real = MakeDrivePulse(0.1);
        var clocks = new Dictionary<string, double> { [Drive] = 5.1e9, [Clock] = 7e9 };
        using var builder = new ScheduleBuilder("every operation", 2, clocks, 1e-3);
        PlacePulses(builder, both);
        using var inner = new ScheduleBuilder("inner", 2);
        inner.Add(both);
        using var schedule = inner.Build();
        foreach (var operation in MakeFullGates().Concat(MakeFullPulses(both, real)))
        {
            builder.Add(operation);
        }
        builder.Add(Operation.Subschedule(schedule));
        return builder.Build();
    }

    private static Operation[] MakeRequiredGates()
    {
        return
        [
            Operation.X("q0"), Operation.Y("q0"), Operation.X90("q0"), Operation.Y90("q0"), Operation.Z("q0"),
            Operation.Z90("q0"), Operation.S("q0"), Operation.SDagger("q0"), Operation.T("q0"),
            Operation.TDagger("q0"), Operation.H(["q0"]), Operation.Reset(["q0", "q1"]), Operation.Cz("q0", "q1"),
            Operation.Cnot("q0", "q1"), Operation.Rxy(90, 30, "q0"), Operation.Rz(90, "q0"),
            Operation.Measure(["q0"]), Operation.ConditionalReset("q0"), Operation.IdlePulse(1e-9),
        ];
    }

    private static Operation[] MakeRequiredPulses(Operation bare)
    {
        var readings = new Dictionary<string, double> { ["a"] = 2 };
        return
        [
            bare,
            Operation.DragPulse(0.5, 0.1, 2e-8, Port, Clock),
            Operation.GaussPulse(0.5, 2e-8, Mw),
            Operation.RampPulse(0.5, 2e-8, Mw),
            Operation.SoftSquarePulse(0.5, 2e-8, Mw),
            Operation.NumericalPulse([0, Complex.ImaginaryOne], [0, 1e-9], Mw),
            Operation.VoltageOffset(0.1, 0.2, Mw),
            Operation.ShiftClockPhase(90, Clock),
            Operation.SetClockPhase(90, Clock),
            Operation.ResetClockPhase(Clock),
            Operation.SetClockFrequency(Clock),
            Operation.ReadClockPhase(Clock, "a"),
            Operation.ShiftClockPhaseByReadings(1, Clock, readings),
            Operation.SetClockPhaseByReadings(1, Clock, readings),
            Operation.StretchDelay(1e-9, readings),
            Operation.Synchronize(),
            Operation.IqIntegration(Port, Clock, "iq"),
            Operation.ThresholdedIqIntegration(Port, Clock, 1e-6, "thresholded"),
            Operation.Trace(Port, Clock, 1e-6, "trace"),
            Operation.TriggerCount(Port, Clock, 1e-6, "count"),
            Operation.TriggerCountDistribution(Port, Clock, 1e-6, "distribution"),
            Operation.ThresholdedTriggerCount(Port, Clock, 1e-6, 2, "many"),
            Operation.Timetag(1e-6, Digital, "tag"),
            Operation.TimetagTrace(1e-6, Digital, "tags"),
            Operation.MarkerPulse(1e-6, Digital),
            Operation.Timestamp(Digital),
            Operation.Loop(bare, 3),
            Operation.Loop(Operation.Stepped(bare, 0.05), 2),
            Operation.Conditional(bare, ["m0"]),
        ];
    }

    private static Operation MakeDrivePulse(Complex amplitude)
    {
        return Operation.SquarePulse(amplitude, 2e-8, Mw, Drive, 45);
    }

    /// <summary>Adds a pulse three times, with every argument that places one.</summary>
    private static void PlacePulses(ScheduleBuilder builder, Operation pulse)
    {
        builder.Add(pulse, new Placement { Label = "first" });
        builder.Add(pulse, new Placement
        {
            Label = "second",
            RelTime = 1e-7,
            RefOp = "first",
            RefPt = ReferencePoint.Start,
            RefPtNew = ReferencePoint.Center,
        });
        var constraint = new TimingConstraint
        {
            RelTime = 2e-7,
            RefSchedulable = "first",
            RefPt = ReferencePoint.Center,
            RefPtNew = ReferencePoint.End,
        };
        builder.Add(pulse, new Placement { TimingConstraints = [constraint] });
    }

    private static Operation[] MakeFullGates()
    {
        var overrides = new Dictionary<string, DeviceOverride> { ["amp180"] = 0.4 };
        var measured = new Dictionary<string, DeviceOverride>
        {
            ["reset_clock_phase"] = false,
            ["acq_weight_type"] = "SSB",
        };
        return
        [
            Operation.X("q0", overrides), Operation.Y("q0", overrides), Operation.X90("q0", overrides),
            Operation.Y90("q0", overrides), Operation.Z("q0", overrides), Operation.Z90("q0", overrides),
            Operation.S("q0", overrides), Operation.SDagger("q0", overrides), Operation.T("q0", overrides),
            Operation.TDagger("q0", overrides), Operation.H(["q0"], overrides),
            Operation.Reset(["q0", "q1"], overrides), Operation.Cz("q0", "q1", overrides),
            Operation.Cnot("q0", "q1", overrides), Operation.Rxy(90, 30, "q0", overrides),
            Operation.Rz(90, "q0", overrides),
            Operation.Measure(
                ["q0", "q1"], "measured", "ThresholdedIQIntegration", averageSegmentRepetitions: false,
                feedbackTriggerLabel: "m0", overrides: measured),
            Operation.ConditionalReset("q0", "reset", false),
            Operation.IdlePulse(1e-9),
        ];
    }

    private static Operation[] MakeFullPulses(Operation both, Operation real)
    {
        var readings = new Dictionary<string, double> { ["a"] = 2, ["b"] = 3 };
        return
        [
            both,
            Operation.DragPulse(0.7, 0.1, 4e-8, Mw, Drive, 4e-9, 45),
            Operation.GaussPulse(0.7, 4e-8, Mw, Drive, 4e-9, 45),
            Operation.RampPulse(0.7, 4e-8, Mw, Drive, 45),
            Operation.SoftSquarePulse(0.7, 4e-8, Mw, Drive, 45),
            Operation.NumericalPulse(
                [0, Complex.ImaginaryOne], [0, 1e-9], Mw, Drive, 0.7, Interpolation.Cubic, 45),
            Operation.VoltageOffset(0.1, 0.2, Mw, Drive),
            Operation.ShiftClockPhase(90, Clock),
            Operation.SetClockPhase(90, Clock),
            Operation.ResetClockPhase(Clock),
            Operation.SetClockFrequency(Clock, 7e9),
            Operation.ReadClockPhase(Clock, "a"),
            Operation.ShiftClockPhaseByReadings(1, Clock, readings),
            Operation.SetClockPhaseByReadings(1, Clock, readings),
            Operation.StretchDelay(1e-9, readings),
            Operation.Synchronize(),
            Operation.IqIntegration(Port, Clock, "iq", 1e-6, [0.5, 1], [0.25, 0.75], false),
            Operation.ThresholdedIqIntegration(Port, Clock, 1e-6, "thresholded", 30, 0.5, false, "m1"),
            Operation.Trace(Port, Clock, 1e-6, "trace"),
            Operation.TriggerCount(Port, Clock, 1e-6, "count", false, 1e-9, 2e-9),
            Operation.TriggerCountDistribution(Port, Clock, 1e-6, "distribution", 1e-9, 2e-9),
            Operation.ThresholdedTriggerCount(
                Port, Clock, 1e-6, 2, "many", TriggerCondition.LessThan, false, "m2"),
            Operation.Timetag(
                1e-6, Digital, "tag", Marker, false, TimeSource.Last, TimeRef.Port, "q1:switch", 1e-9, 2e-9),
            Operation.TimetagTrace(1e-6, Digital, "tags", Marker, TimeRef.Port, "q1:switch", 1e-9, 2e-9),
            Operation.MarkerPulse(1e-6, Digital, Marker, 1e-9, 2e-9),
            Operation.Timestamp(Digital, Marker),
            Operation.Loop(both, 3, LoopStrategy.Unrolled),
            Operation.Loop(Operation.Stepped(real, 0.05), 2),
            Operation.Conditional(both, ["m0", "m1"], TriggerOperator.And),
        ];
    }
}
