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

using System.Diagnostics.CodeAnalysis;
using System.Numerics;
using QraceControl.Generated;

namespace Qrace.Control;

/// <summary>
/// One operation of a schedule: a gate, a pulse, an acquisition or control flow, with the names and units of
/// qblox-scheduler. A <see cref="ScheduleBuilder"/> places it.
/// </summary>
public sealed class Operation
{
    private Operation(QraceControlOperation handle)
    {
        Handle = handle;
    }

    internal QraceControlOperation Handle { get; }

    /// <summary>A rotation of a qubit by 180 degrees about x.</summary>
    public static Operation X(string qubit, IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.X, [qubit], overrides);
    }

    /// <summary>A rotation of a qubit by 180 degrees about y.</summary>
    public static Operation Y(string qubit, IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.Y, [qubit], overrides);
    }

    /// <summary>A rotation of a qubit by 90 degrees about x.</summary>
    public static Operation X90(string qubit, IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.X90, [qubit], overrides);
    }

    /// <summary>A rotation of a qubit by 90 degrees about y.</summary>
    public static Operation Y90(string qubit, IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.Y90, [qubit], overrides);
    }

    /// <summary>A rotation of a qubit by 180 degrees about z.</summary>
    public static Operation Z(string qubit, IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.Z, [qubit], overrides);
    }

    /// <summary>A rotation of a qubit by 90 degrees about z.</summary>
    public static Operation Z90(string qubit, IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.Z90, [qubit], overrides);
    }

    /// <summary>A rotation of a qubit by 90 degrees about z.</summary>
    public static Operation S(string qubit, IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.S, [qubit], overrides);
    }

    /// <summary>A rotation of a qubit by -90 degrees about z.</summary>
    public static Operation SDagger(string qubit, IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.SDagger, [qubit], overrides);
    }

    /// <summary>A rotation of a qubit by 45 degrees about z.</summary>
    public static Operation T(string qubit, IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.T, [qubit], overrides);
    }

    /// <summary>A rotation of a qubit by -45 degrees about z.</summary>
    public static Operation TDagger(string qubit, IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.TDagger, [qubit], overrides);
    }

    /// <summary>A Hadamard gate on each of its qubits.</summary>
    public static Operation H(
        IReadOnlyList<string> qubits,
        IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.H, qubits, overrides);
    }

    /// <summary>Waits for the qubits to relax.</summary>
    public static Operation Reset(
        IReadOnlyList<string> qubits,
        IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.Reset, qubits, overrides);
    }

    /// <summary>A controlled Z gate.</summary>
    public static Operation Cz(
        string control,
        string target,
        IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.Cz, [control, target], overrides);
    }

    /// <summary>A controlled X gate.</summary>
    public static Operation Cnot(
        string control,
        string target,
        IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return Gate(QraceControlGate.Cnot, [control, target], overrides);
    }

    /// <summary>A rotation of a qubit by theta degrees about the axis of the equator at phi degrees from x.</summary>
    public static Operation Rxy(
        double theta,
        double phi,
        string qubit,
        IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        var written = DeviceOverride.WriteAll(overrides);
        return new Operation(QraceControlApi.OperationRxy(theta, phi, Check(qubit), written));
    }

    /// <summary>A rotation of a qubit by theta degrees about z.</summary>
    public static Operation Rz(
        double theta,
        string qubit,
        IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return new Operation(QraceControlApi.OperationRz(theta, Check(qubit), DeviceOverride.WriteAll(overrides)));
    }

    /// <summary>
    /// A measurement of qubits. The result is under <paramref name="acqLabel"/>, or the device's label, and is sent
    /// to conditional operations under <paramref name="feedbackTriggerLabel"/>.
    /// </summary>
    public static Operation Measure(
        IReadOnlyList<string> qubits,
        string? acqLabel = null,
        string? acqProtocol = null,
        bool? averageSegmentRepetitions = null,
        string? feedbackTriggerLabel = null,
        IReadOnlyDictionary<string, DeviceOverride>? overrides = null)
    {
        return new Operation(QraceControlApi.OperationMeasure(
            CheckAll(qubits), Check(acqLabel), Check(acqProtocol), averageSegmentRepetitions,
            Check(feedbackTriggerLabel), DeviceOverride.WriteAll(overrides)));
    }

    /// <summary>A measurement of a qubit that turns it to 0 if it is found in 1.</summary>
    public static Operation ConditionalReset(
        string qubit,
        string? acqLabel = null,
        bool? averageSegmentRepetitions = null)
    {
        return new Operation(
            QraceControlApi.OperationConditionalReset(Check(qubit), Check(acqLabel), averageSegmentRepetitions));
    }

    /// <summary>Nothing, for a duration in seconds.</summary>
    public static Operation IdlePulse(double duration)
    {
        return new Operation(QraceControlApi.OperationIdlePulse(duration));
    }

    /// <summary>A pulse of a constant amplitude. A clock that is left out is <c>cl0.baseband</c>.</summary>
    public static Operation SquarePulse(
        Complex amplitude,
        double duration,
        string port,
        string? clock = null,
        double phase = 0)
    {
        return new Operation(
            QraceControlApi.OperationSquarePulse(Write(amplitude), duration, Check(port), Check(clock), phase));
    }

    /// <summary>A Gaussian with its derivative on the other quadrature. Sigma is an eighth of the duration.</summary>
    public static Operation DragPulse(
        double amplitude,
        double beta,
        double duration,
        string port,
        string clock,
        double? sigma = null,
        double phase = 0)
    {
        return new Operation(
            QraceControlApi.OperationDragPulse(amplitude, beta, duration, Check(port), Check(clock), sigma, phase));
    }

    /// <summary>A Gaussian. Sigma is an eighth of the duration if it is left out.</summary>
    public static Operation GaussPulse(
        double amplitude,
        double duration,
        string port,
        string? clock = null,
        double? sigma = null,
        double phase = 0)
    {
        return new Operation(QraceControlApi.OperationGaussPulse(amplitude, duration, Check(port), Check(clock), sigma, phase));
    }

    /// <summary>A line from zero to the amplitude.</summary>
    public static Operation RampPulse(
        double amplitude,
        double duration,
        string port,
        string? clock = null,
        double phase = 0)
    {
        return new Operation(QraceControlApi.OperationRampPulse(amplitude, duration, Check(port), Check(clock), phase));
    }

    /// <summary>A square with Hann-shaped edges.</summary>
    public static Operation SoftSquarePulse(
        double amplitude,
        double duration,
        string port,
        string? clock = null,
        double phase = 0)
    {
        return new Operation(QraceControlApi.OperationSoftSquarePulse(amplitude, duration, Check(port), Check(clock), phase));
    }

    /// <summary>A pulse of samples, each at its time from the start of the pulse, scaled by the amplitude.</summary>
    public static Operation NumericalPulse(
        IReadOnlyList<Complex> samples,
        IReadOnlyList<double> tSamples,
        string port,
        string? clock = null,
        Complex? amplitude = null,
        Interpolation? interpolation = null,
        double phase = 0)
    {
        return new Operation(QraceControlApi.OperationNumericalPulse(
            [.. samples.Select(Write)], [.. tSamples], Check(port), Check(clock),
            amplitude is Complex scale ? Write(scale) : null, (uint)(interpolation ?? 0), phase));
    }

    /// <summary>A constant output level, which holds until it is set again.</summary>
    public static Operation VoltageOffset(double offsetPathI, double offsetPathQ, string port, string? clock = null)
    {
        return new Operation(QraceControlApi.OperationVoltageOffset(offsetPathI, offsetPathQ, Check(port), Check(clock)));
    }

    /// <summary>Shifts the phase of a clock, in degrees.</summary>
    public static Operation ShiftClockPhase(double phaseShift, string clock)
    {
        return new Operation(QraceControlApi.OperationShiftClockPhase(phaseShift, Check(clock)));
    }

    /// <summary>Sets the phase of a clock, in degrees, whatever it was shifted by before.</summary>
    public static Operation SetClockPhase(double phase, string clock)
    {
        return new Operation(QraceControlApi.OperationSetClockPhase(phase, Check(clock)));
    }

    /// <summary>Sets the phase of a clock to 0.</summary>
    public static Operation ResetClockPhase(string clock)
    {
        return new Operation(QraceControlApi.OperationResetClockPhase(Check(clock)));
    }

    /// <summary>Sets the frequency of a clock, in hertz, or returns it to its own if that is left out.</summary>
    public static Operation SetClockFrequency(string clock, double? frequency = null)
    {
        return new Operation(QraceControlApi.OperationSetClockFrequency(Check(clock), frequency));
    }

    /// <summary>Keeps the phase a clock has by then under a name.</summary>
    public static Operation ReadClockPhase(string clock, string reading)
    {
        return new Operation(QraceControlApi.OperationReadClockPhase(Check(clock), Check(reading)));
    }

    /// <summary>Shifts the phase of a clock by degrees and by each reading times its factor.</summary>
    public static Operation ShiftClockPhaseByReadings(
        double phaseShift,
        string clock,
        IReadOnlyDictionary<string, double> readings)
    {
        return new Operation(QraceControlApi.OperationShiftClockPhaseByReadings(
            phaseShift, Check(clock), CheckAll([.. readings.Keys]), [.. readings.Values]));
    }

    /// <summary>Sets the phase of a clock to degrees and each reading times its factor.</summary>
    public static Operation SetClockPhaseByReadings(
        double phase,
        string clock,
        IReadOnlyDictionary<string, double> readings)
    {
        return new Operation(QraceControlApi.OperationSetClockPhaseByReadings(
            phase, Check(clock), CheckAll([.. readings.Keys]), [.. readings.Values]));
    }

    /// <summary>A wait of a duration and of each stretch times its factor, which compiling solves.</summary>
    public static Operation StretchDelay(double duration, IReadOnlyDictionary<string, double> stretches)
    {
        return new Operation(
            QraceControlApi.OperationStretchDelay(duration, CheckAll([.. stretches.Keys]), [.. stretches.Values]));
    }

    /// <summary>A point where lines meet, which the lines with a stretch end at.</summary>
    public static Operation Synchronize()
    {
        return new Operation(QraceControlApi.OperationSynchronize());
    }

    /// <summary>
    /// Integrates the input against weights, real ones for each path, or a square window if they are left out. A
    /// duration that is left out is a nanosecond per weight.
    /// </summary>
    public static Operation IqIntegration(
        string port,
        string clock,
        string acqLabel,
        double? duration = null,
        IReadOnlyList<double>? weightsA = null,
        IReadOnlyList<double>? weightsB = null,
        bool? averageSegmentRepetitions = null)
    {
        return new Operation(QraceControlApi.OperationIqIntegration(
            Check(port), Check(clock), duration, Check(acqLabel), [.. weightsA ?? []], [.. weightsB ?? []],
            averageSegmentRepetitions));
    }

    /// <summary>Integrates the input and compares the result, rotated by degrees, with a threshold.</summary>
    public static Operation ThresholdedIqIntegration(
        string port,
        string clock,
        double duration,
        string acqLabel,
        double acqRotation = 0,
        double acqThreshold = 0,
        bool? averageSegmentRepetitions = null,
        string? feedbackTriggerLabel = null)
    {
        return new Operation(QraceControlApi.OperationThresholdedIqIntegration(
            Check(port), Check(clock), duration, Check(acqLabel), acqRotation, acqThreshold,
            averageSegmentRepetitions, Check(feedbackTriggerLabel)));
    }

    /// <summary>Records the raw input.</summary>
    public static Operation Trace(string port, string clock, double duration, string acqLabel)
    {
        return new Operation(QraceControlApi.OperationTrace(duration, Check(port), Check(clock), Check(acqLabel)));
    }

    /// <summary>Counts the triggers on an input. The fine delays move the window by less than a nanosecond.</summary>
    public static Operation TriggerCount(
        string port,
        string clock,
        double duration,
        string acqLabel,
        bool? averageSegmentRepetitions = null,
        double fineStartDelay = 0,
        double fineEndDelay = 0)
    {
        return new Operation(QraceControlApi.OperationTriggerCount(
            Check(port), Check(clock), duration, Check(acqLabel), averageSegmentRepetitions, fineStartDelay,
            fineEndDelay));
    }

    /// <summary>Counts the triggers on an input, and keeps how many repetitions had each count.</summary>
    public static Operation TriggerCountDistribution(
        string port,
        string clock,
        double duration,
        string acqLabel,
        double fineStartDelay = 0,
        double fineEndDelay = 0)
    {
        return new Operation(QraceControlApi.OperationTriggerCountDistribution(
            Check(port), Check(clock), duration, Check(acqLabel), fineStartDelay, fineEndDelay));
    }

    /// <summary>Compares the count of the triggers on an input with a threshold.</summary>
    public static Operation ThresholdedTriggerCount(
        string port,
        string clock,
        double duration,
        int threshold,
        string acqLabel,
        TriggerCondition? feedbackTriggerCondition = null,
        bool? averageSegmentRepetitions = null,
        string? feedbackTriggerLabel = null)
    {
        return new Operation(QraceControlApi.OperationThresholdedTriggerCount(
            Check(port), Check(clock), duration, Arguments.CheckCount(threshold, nameof(threshold)),
            (uint)(feedbackTriggerCondition ?? 0), Check(acqLabel), averageSegmentRepetitions,
            Check(feedbackTriggerLabel)));
    }

    /// <summary>Records the time of one trigger on an input. A clock that is left out is <c>digital</c>.</summary>
    public static Operation Timetag(
        double duration,
        string port,
        string acqLabel,
        string? clock = null,
        bool? averageSegmentRepetitions = null,
        TimeSource? timeSource = null,
        TimeRef? timeRef = null,
        string? timeRefPort = null,
        double fineStartDelay = 0,
        double fineEndDelay = 0)
    {
        return new Operation(QraceControlApi.OperationTimetag(
            duration, Check(port), Check(clock), Check(acqLabel), averageSegmentRepetitions, (uint)(timeSource ?? 0),
            (uint)(timeRef ?? 0), Check(timeRefPort), fineStartDelay, fineEndDelay));
    }

    /// <summary>Records the times of all the triggers on an input, counted as a time tag counts them.</summary>
    public static Operation TimetagTrace(
        double duration,
        string port,
        string acqLabel,
        string? clock = null,
        TimeRef? timeRef = null,
        string? timeRefPort = null,
        double fineStartDelay = 0,
        double fineEndDelay = 0)
    {
        return new Operation(QraceControlApi.OperationTimetagTrace(
            duration, Check(port), Check(clock), Check(acqLabel), (uint)(timeRef ?? 0), Check(timeRefPort),
            fineStartDelay, fineEndDelay));
    }

    /// <summary>A digital output high for a duration.</summary>
    public static Operation MarkerPulse(
        double duration,
        string port,
        string? clock = null,
        double fineStartDelay = 0,
        double fineEndDelay = 0)
    {
        return new Operation(
            QraceControlApi.OperationMarkerPulse(duration, Check(port), Check(clock), fineStartDelay, fineEndDelay));
    }

    /// <summary>Marks the instant that time tags counted from a timestamp are counted from.</summary>
    public static Operation Timestamp(string port, string? clock = null)
    {
        return new Operation(QraceControlApi.OperationTimestamp(Check(port), Check(clock)));
    }

    /// <summary>A whole schedule as one operation.</summary>
    public static Operation Subschedule(Schedule schedule)
    {
        ArgumentNullException.ThrowIfNull(schedule);
        return new Operation(QraceControlApi.OperationSchedule(schedule.Handle));
    }

    /// <summary>Does the body a number of times, one after the other.</summary>
    public static Operation Loop(Operation body, int repetitions, LoopStrategy? strategy = null)
    {
        ArgumentNullException.ThrowIfNull(body);
        var count = Arguments.CheckCount(repetitions, nameof(repetitions));
        return new Operation(QraceControlApi.OperationLoop(body.Handle, count, (uint)(strategy ?? 0)));
    }

    /// <summary>
    /// A pulse of which a parameter is <paramref name="step"/> more in each pass of the loop it is in: the
    /// amplitude of a pulse, the frequency, phase shift or duration of what sets or waits.
    /// </summary>
    public static Operation Stepped(Operation operation, double step)
    {
        ArgumentNullException.ThrowIfNull(operation);
        return new Operation(QraceControlApi.OperationStepped(operation.Handle, step));
    }

    /// <summary>Does the body only if the measurements with the labels came to 1 as the operator says.</summary>
    public static Operation Conditional(
        Operation body,
        IReadOnlyList<string> feedbackTriggerLabels,
        TriggerOperator? triggerOperator = null)
    {
        ArgumentNullException.ThrowIfNull(body);
        return new Operation(QraceControlApi.OperationConditional(
            body.Handle, CheckAll(feedbackTriggerLabels), (uint)(triggerOperator ?? 0)));
    }

    private static Operation Gate(
        QraceControlGate gate,
        IReadOnlyList<string> qubits,
        IReadOnlyDictionary<string, DeviceOverride>? overrides)
    {
        return new Operation(QraceControlApi.OperationGate(gate, CheckAll(qubits), DeviceOverride.WriteAll(overrides)));
    }

    [return: NotNullIfNotNull(nameof(text))]
    private static string? Check(string? text)
    {
        return text is null ? null : Arguments.CheckText(text, nameof(text));
    }

    private static string[] CheckAll(IReadOnlyList<string> texts)
    {
        ArgumentNullException.ThrowIfNull(texts);
        return [.. texts.Select(text => Arguments.CheckText(text, nameof(texts)))];
    }

    private static QraceControlComplex Write(Complex number)
    {
        return new QraceControlComplex { Re = number.Real, Im = number.Imaginary };
    }
}
