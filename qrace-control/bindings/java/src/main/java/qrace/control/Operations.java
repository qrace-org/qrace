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

package qrace.control;

import java.util.ArrayList;
import java.util.Collection;
import java.util.List;
import java.util.Map;
import qrace.control.QraceControlLayer.QraceControlApi;
import qrace.control.QraceControlLayer.QraceControlComplex;
import qrace.control.QraceControlLayer.QraceControlDeviceOverride;
import qrace.control.QraceControlLayer.QraceControlGate;
import qrace.control.QraceControlLayer.QraceControlOperation;
import qrace.control.QraceControlLayer.QraceControlOverrideKind;

/**
 * The operations of a schedule: gates, pulse-level operations and control flow, with the fields and the names
 * of qblox-scheduler's. Each method makes one, which the library checks, and a {@link ScheduleBuilder} places
 * it. Durations are seconds, angles and phases degrees, frequencies hertz, and amplitudes fractions of the
 * full scale of the output. A {@code clock} that is null is that of the operation, and {@code deviceOverrides}
 * are what a gate is played with on this occasion, in place of what the device configuration says: a number,
 * a text or a truth value by name.
 */
public final class Operations {
    static {
        NativeLibrary.QRACE_CONTROL.load();
    }

    private Operations() {
    }

    /** How the values between the samples of a {@link #numericalPulse} are found. */
    public enum Interpolation { LINEAR, NEAREST, ZERO, SLINEAR, QUADRATIC, CUBIC }

    /** Whether the cluster loops, or the loop is written out. */
    public enum LoopStrategy { REALTIME, UNROLLED }

    /** How the triggers of a conditional operation are combined. */
    public enum TriggerOperator { OR, NOR, AND, NAND, XOR, XNOR }

    /** What a count is compared to its threshold by. */
    public enum TriggerCondition { LESS_THAN, GREATER_THAN_EQUAL_TO }

    /** Which trigger of a window its time tag is of. */
    public enum TimeSource { FIRST, SECOND, LAST }

    /** What a time tag is counted from. */
    public enum TimeRef { START, END, FIRST, TIMESTAMP, PORT }

    /** A turn of half a circle around the X axis. */
    public static Operation x(String qubit) {
        return x(qubit, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation x(String qubit, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.X, List.of(qubit), deviceOverrides));
    }

    /** A turn of half a circle around the Y axis. */
    public static Operation y(String qubit) {
        return y(qubit, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation y(String qubit, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.Y, List.of(qubit), deviceOverrides));
    }

    /** A quarter turn around the X axis. */
    public static Operation x90(String qubit) {
        return x90(qubit, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation x90(String qubit, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.X90, List.of(qubit), deviceOverrides));
    }

    /** A quarter turn around the Y axis. */
    public static Operation y90(String qubit) {
        return y90(qubit, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation y90(String qubit, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.Y90, List.of(qubit), deviceOverrides));
    }

    /** A turn of half a circle around the Z axis. */
    public static Operation z(String qubit) {
        return z(qubit, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation z(String qubit, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.Z, List.of(qubit), deviceOverrides));
    }

    /** A quarter turn around the Z axis. */
    public static Operation z90(String qubit) {
        return z90(qubit, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation z90(String qubit, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.Z90, List.of(qubit), deviceOverrides));
    }

    /** The S gate. */
    public static Operation s(String qubit) {
        return s(qubit, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation s(String qubit, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.S, List.of(qubit), deviceOverrides));
    }

    /** The inverse of the S gate. */
    public static Operation sDagger(String qubit) {
        return sDagger(qubit, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation sDagger(String qubit, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.S_DAGGER, List.of(qubit), deviceOverrides));
    }

    /** The T gate. */
    public static Operation t(String qubit) {
        return t(qubit, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation t(String qubit, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.T, List.of(qubit), deviceOverrides));
    }

    /** The inverse of the T gate. */
    public static Operation tDagger(String qubit) {
        return tDagger(qubit, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation tDagger(String qubit, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.T_DAGGER, List.of(qubit), deviceOverrides));
    }

    /** A Hadamard gate on each qubit. */
    public static Operation h(List<String> qubits) {
        return h(qubits, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation h(List<String> qubits, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.H, qubits, deviceOverrides));
    }

    /** Puts each qubit in 0. */
    public static Operation reset(List<String> qubits) {
        return reset(qubits, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation reset(List<String> qubits, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.RESET, qubits, deviceOverrides));
    }

    /** A controlled Z. */
    public static Operation cz(String control, String target) {
        return cz(control, target, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation cz(String control, String target, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.CZ, List.of(control, target), deviceOverrides));
    }

    /** A controlled NOT. */
    public static Operation cnot(String control, String target) {
        return cnot(control, target, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation cnot(String control, String target, Map<String, Object> deviceOverrides) {
        return new Operation(makeGate(QraceControlGate.CNOT, List.of(control, target), deviceOverrides));
    }

    /** A rotation by {@code theta} around an axis of the equator at {@code phi}. */
    public static Operation rxy(double theta, double phi, String qubit) {
        return rxy(theta, phi, qubit, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation rxy(double theta, double phi, String qubit, Map<String, Object> deviceOverrides) {
        checkTexts(qubit);
        return new Operation(QraceControlApi.operationRxy(theta, phi, qubit, toOverrides(deviceOverrides)));
    }

    /** A rotation by {@code theta} around the Z axis. */
    public static Operation rz(double theta, String qubit) {
        return rz(theta, qubit, null);
    }

    /** The same, with what may be left out, each null for its default: {@code deviceOverrides}. */
    public static Operation rz(double theta, String qubit, Map<String, Object> deviceOverrides) {
        checkTexts(qubit);
        return new Operation(QraceControlApi.operationRz(theta, qubit, toOverrides(deviceOverrides)));
    }

    /** Measures qubits, each into the label {@code acqLabel} or its own name. */
    public static Operation measure(List<String> qubits) {
        return measure(qubits, null, null, null, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code acqLabel}, {@code acqProtocol},
     * {@code averageSegmentRepetitions}, {@code feedbackTriggerLabel}, {@code deviceOverrides}.
     */
    public static Operation measure(List<String> qubits, String acqLabel, String acqProtocol,
            Boolean averageSegmentRepetitions, String feedbackTriggerLabel, Map<String, Object> deviceOverrides) {
        checkTexts(acqLabel, acqProtocol, feedbackTriggerLabel);
        return new Operation(QraceControlApi.operationMeasure(
            toTexts(qubits), acqLabel, acqProtocol, averageSegmentRepetitions, feedbackTriggerLabel,
            toOverrides(deviceOverrides)));
    }

    /** Measures a qubit and flips it if it was 1. */
    public static Operation conditionalReset(String qubit) {
        return conditionalReset(qubit, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code acqLabel},
     * {@code averageSegmentRepetitions}.
     */
    public static Operation conditionalReset(String qubit, String acqLabel, Boolean averageSegmentRepetitions) {
        checkTexts(qubit, acqLabel);
        return new Operation(QraceControlApi.operationConditionalReset(qubit, acqLabel, averageSegmentRepetitions));
    }

    /** Nothing, for a duration. */
    public static Operation idlePulse(double duration) {
        return new Operation(QraceControlApi.operationIdlePulse(duration));
    }

    /** A pulse of one real amplitude. */
    public static Operation squarePulse(double amplitude, double duration, String port) {
        return squarePulse(new Complex(amplitude, 0), duration, port);
    }

    /** A pulse of one amplitude. */
    public static Operation squarePulse(Complex amplitude, double duration, String port) {
        return squarePulse(amplitude, duration, port, null, null);
    }

    /** The same, with what may be left out, each null for its default: {@code clock}, {@code phase}. */
    public static Operation squarePulse(Complex amplitude, double duration, String port, String clock,
            Double phase) {
        checkTexts(port, clock);
        return new Operation(QraceControlApi.operationSquarePulse(toLayer(amplitude), duration, port, clock, orZero(phase)));
    }

    /** A Gaussian with its derivative on the other quadrature, {@code beta} times. */
    public static Operation dragPulse(double amplitude, double beta, double duration, String port, String clock) {
        return dragPulse(amplitude, beta, duration, port, clock, null, null);
    }

    /** The same, with what may be left out, each null for its default: {@code sigma}, {@code phase}. */
    public static Operation dragPulse(double amplitude, double beta, double duration, String port, String clock,
            Double sigma, Double phase) {
        checkTexts(port, clock);
        return new Operation(QraceControlApi.operationDragPulse(
            amplitude, beta, duration, port, clock, sigma, orZero(phase)));
    }

    /** A Gaussian. */
    public static Operation gaussPulse(double amplitude, double duration, String port) {
        return gaussPulse(amplitude, duration, port, null, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code clock}, {@code sigma}, {@code phase}.
     */
    public static Operation gaussPulse(double amplitude, double duration, String port, String clock, Double sigma,
            Double phase) {
        checkTexts(port, clock);
        return new Operation(QraceControlApi.operationGaussPulse(amplitude, duration, port, clock, sigma, orZero(phase)));
    }

    /** A pulse that rises from 0 to its amplitude. */
    public static Operation rampPulse(double amplitude, double duration, String port) {
        return rampPulse(amplitude, duration, port, null, null);
    }

    /** The same, with what may be left out, each null for its default: {@code clock}, {@code phase}. */
    public static Operation rampPulse(double amplitude, double duration, String port, String clock, Double phase) {
        checkTexts(port, clock);
        return new Operation(QraceControlApi.operationRampPulse(amplitude, duration, port, clock, orZero(phase)));
    }

    /** A square pulse with soft edges. */
    public static Operation softSquarePulse(double amplitude, double duration, String port) {
        return softSquarePulse(amplitude, duration, port, null, null);
    }

    /** The same, with what may be left out, each null for its default: {@code clock}, {@code phase}. */
    public static Operation softSquarePulse(double amplitude, double duration, String port, String clock,
            Double phase) {
        checkTexts(port, clock);
        return new Operation(QraceControlApi.operationSoftSquarePulse(amplitude, duration, port, clock, orZero(phase)));
    }

    /** A pulse of samples at the times {@code tSamples}, with the values between them found. */
    public static Operation numericalPulse(List<Complex> samples, List<Double> tSamples, String port) {
        return numericalPulse(samples, tSamples, port, null, null, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code clock}, {@code amplitude},
     * {@code interpolation}, {@code phase}.
     */
    public static Operation numericalPulse(List<Complex> samples, List<Double> tSamples, String port, String clock,
            Complex amplitude, Interpolation interpolation, Double phase) {
        checkTexts(port, clock);
        return new Operation(QraceControlApi.operationNumericalPulse(
            samples.stream().map(Operations::toLayer).toArray(QraceControlComplex[]::new), toArray(tSamples), port, clock,
            toLayer(amplitude == null ? new Complex(1, 0) : amplitude), toNumber(interpolation), orZero(phase)));
    }

    /** An offset on each path of an output, which stays until another is set. */
    public static Operation voltageOffset(double offsetPathI, double offsetPathQ, String port) {
        return voltageOffset(offsetPathI, offsetPathQ, port, null);
    }

    /** The same, with what may be left out, each null for its default: {@code clock}. */
    public static Operation voltageOffset(double offsetPathI, double offsetPathQ, String port, String clock) {
        checkTexts(port, clock);
        return new Operation(QraceControlApi.operationVoltageOffset(offsetPathI, offsetPathQ, port, clock));
    }

    /** Shifts the phase of a clock, in degrees. */
    public static Operation shiftClockPhase(double phaseShift, String clock) {
        checkTexts(clock);
        return new Operation(QraceControlApi.operationShiftClockPhase(phaseShift, clock));
    }

    /** Sets the phase of a clock, in degrees. */
    public static Operation setClockPhase(double phase, String clock) {
        checkTexts(clock);
        return new Operation(QraceControlApi.operationSetClockPhase(phase, clock));
    }

    /** Sets the phase of a clock to 0. */
    public static Operation resetClockPhase(String clock) {
        checkTexts(clock);
        return new Operation(QraceControlApi.operationResetClockPhase(clock));
    }

    /** Sets the frequency of a clock, in hertz: back to that of the schedule if null. */
    public static Operation setClockFrequency(String clock) {
        return setClockFrequency(clock, null);
    }

    /** The same, with what may be left out, each null for its default: {@code frequency}. */
    public static Operation setClockFrequency(String clock, Double frequency) {
        checkTexts(clock);
        return new Operation(QraceControlApi.operationSetClockFrequency(clock, frequency));
    }

    /** Keeps the phase of a clock under the name {@code reading}. */
    public static Operation readClockPhase(String clock, String reading) {
        checkTexts(clock, reading);
        return new Operation(QraceControlApi.operationReadClockPhase(clock, reading));
    }

    /** Shifts the phase of a clock by {@code phaseShift} and each reading times its factor. */
    public static Operation shiftClockPhaseByReadings(String clock, double phaseShift,
            Map<String, Double> readings) {
        checkTexts(clock);
        return new Operation(QraceControlApi.operationShiftClockPhaseByReadings(
            phaseShift, clock, toNames(readings), toFactors(readings)));
    }

    /** Sets the phase of a clock to {@code phase} and each reading times its factor. */
    public static Operation setClockPhaseByReadings(String clock, double phase, Map<String, Double> readings) {
        checkTexts(clock);
        return new Operation(QraceControlApi.operationSetClockPhaseByReadings(
            phase, clock, toNames(readings), toFactors(readings)));
    }

    /** A delay as long as {@code duration} and each named stretch times its factor. */
    public static Operation stretchDelay(double duration, Map<String, Double> stretches) {
        return new Operation(QraceControlApi.operationStretchDelay(duration, toNames(stretches), toFactors(stretches)));
    }

    /** Lines up what comes after it on every port. */
    public static Operation synchronize() {
        return new Operation(QraceControlApi.operationSynchronize());
    }

    /** Integrates an input into a point of the IQ plane, with weights of its own if they are given. */
    public static Operation iqIntegration(String port, String clock, String acqLabel) {
        return iqIntegration(port, clock, null, acqLabel, null, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code duration}, {@code weightsA},
     * {@code weightsB}, {@code averageSegmentRepetitions}.
     */
    public static Operation iqIntegration(String port, String clock, Double duration, String acqLabel,
            List<Double> weightsA, List<Double> weightsB, Boolean averageSegmentRepetitions) {
        checkTexts(port, clock, acqLabel);
        return new Operation(QraceControlApi.operationIqIntegration(
            port, clock, duration, acqLabel, toArray(weightsA), toArray(weightsB), averageSegmentRepetitions));
    }

    /** Integrates an input into a 0 or a 1, by the side of a threshold its point is on. */
    public static Operation thresholdedIqIntegration(String port, String clock, double duration, String acqLabel) {
        return thresholdedIqIntegration(port, clock, duration, acqLabel, null, null, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code acqRotation}, {@code acqThreshold},
     * {@code averageSegmentRepetitions}, {@code feedbackTriggerLabel}.
     */
    public static Operation thresholdedIqIntegration(String port, String clock, double duration, String acqLabel,
            Double acqRotation, Double acqThreshold, Boolean averageSegmentRepetitions,
            String feedbackTriggerLabel) {
        checkTexts(port, clock, acqLabel, feedbackTriggerLabel);
        return new Operation(QraceControlApi.operationThresholdedIqIntegration(
            port, clock, duration, acqLabel, orZero(acqRotation), orZero(acqThreshold), averageSegmentRepetitions,
            feedbackTriggerLabel));
    }

    /** Acquires an input sample by sample. */
    public static Operation trace(double duration, String port, String clock, String acqLabel) {
        checkTexts(port, clock, acqLabel);
        return new Operation(QraceControlApi.operationTrace(duration, port, clock, acqLabel));
    }

    /** Counts the triggers on an input. */
    public static Operation triggerCount(String port, String clock, double duration, String acqLabel) {
        return triggerCount(port, clock, duration, acqLabel, null, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code averageSegmentRepetitions},
     * {@code fineStartDelay}, {@code fineEndDelay}.
     */
    public static Operation triggerCount(String port, String clock, double duration, String acqLabel,
            Boolean averageSegmentRepetitions, Double fineStartDelay, Double fineEndDelay) {
        checkTexts(port, clock, acqLabel);
        return new Operation(QraceControlApi.operationTriggerCount(
            port, clock, duration, acqLabel, averageSegmentRepetitions, orZero(fineStartDelay),
            orZero(fineEndDelay)));
    }

    /** Counts how many repetitions had each count of triggers. */
    public static Operation triggerCountDistribution(String port, String clock, double duration, String acqLabel) {
        return triggerCountDistribution(port, clock, duration, acqLabel, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code fineStartDelay}, {@code fineEndDelay}.
     */
    public static Operation triggerCountDistribution(String port, String clock, double duration, String acqLabel,
            Double fineStartDelay, Double fineEndDelay) {
        checkTexts(port, clock, acqLabel);
        return new Operation(QraceControlApi.operationTriggerCountDistribution(
            port, clock, duration, acqLabel, orZero(fineStartDelay), orZero(fineEndDelay)));
    }

    /** Counts the triggers on an input into a 0 or a 1, against a threshold. */
    public static Operation thresholdedTriggerCount(String port, String clock, double duration, long threshold,
            String acqLabel) {
        return thresholdedTriggerCount(port, clock, duration, threshold, null, acqLabel, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code feedbackTriggerCondition},
     * {@code averageSegmentRepetitions}, {@code feedbackTriggerLabel}.
     */
    public static Operation thresholdedTriggerCount(String port, String clock, double duration, long threshold,
            TriggerCondition feedbackTriggerCondition, String acqLabel, Boolean averageSegmentRepetitions,
            String feedbackTriggerLabel) {
        checkTexts(port, clock, acqLabel, feedbackTriggerLabel);
        return new Operation(QraceControlApi.operationThresholdedTriggerCount(
            port, clock, duration, threshold, toNumber(feedbackTriggerCondition), acqLabel,
            averageSegmentRepetitions, feedbackTriggerLabel));
    }

    /** Acquires when a trigger of a window came. */
    public static Operation timetag(double duration, String port, String acqLabel) {
        return timetag(duration, port, null, acqLabel, null, null, null, null, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code clock},
     * {@code averageSegmentRepetitions}, {@code timeSource}, {@code timeRef}, {@code timeRefPort},
     * {@code fineStartDelay}, {@code fineEndDelay}.
     */
    public static Operation timetag(double duration, String port, String clock, String acqLabel,
            Boolean averageSegmentRepetitions, TimeSource timeSource, TimeRef timeRef, String timeRefPort,
            Double fineStartDelay, Double fineEndDelay) {
        checkTexts(port, clock, acqLabel, timeRefPort);
        return new Operation(QraceControlApi.operationTimetag(
            duration, port, clock, acqLabel, averageSegmentRepetitions, toNumber(timeSource), toNumber(timeRef),
            timeRefPort, orZero(fineStartDelay), orZero(fineEndDelay)));
    }

    /** Acquires when each trigger of a window came. */
    public static Operation timetagTrace(double duration, String port, String acqLabel) {
        return timetagTrace(duration, port, null, acqLabel, null, null, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code clock}, {@code timeRef},
     * {@code timeRefPort}, {@code fineStartDelay}, {@code fineEndDelay}.
     */
    public static Operation timetagTrace(double duration, String port, String clock, String acqLabel,
            TimeRef timeRef, String timeRefPort, Double fineStartDelay, Double fineEndDelay) {
        checkTexts(port, clock, acqLabel, timeRefPort);
        return new Operation(QraceControlApi.operationTimetagTrace(
            duration, port, clock, acqLabel, toNumber(timeRef), timeRefPort, orZero(fineStartDelay),
            orZero(fineEndDelay)));
    }

    /** Switches a digital output on for a duration. */
    public static Operation markerPulse(double duration, String port) {
        return markerPulse(duration, port, null, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code clock}, {@code fineStartDelay},
     * {@code fineEndDelay}.
     */
    public static Operation markerPulse(double duration, String port, String clock, Double fineStartDelay,
            Double fineEndDelay) {
        checkTexts(port, clock);
        return new Operation(QraceControlApi.operationMarkerPulse(
            duration, port, clock, orZero(fineStartDelay), orZero(fineEndDelay)));
    }

    /** Marks the time that time tags are counted from. */
    public static Operation timestamp(String port) {
        return timestamp(port, null);
    }

    /** The same, with what may be left out, each null for its default: {@code clock}. */
    public static Operation timestamp(String port, String clock) {
        checkTexts(port, clock);
        return new Operation(QraceControlApi.operationTimestamp(port, clock));
    }

    /** Does an operation {@code repetitions} times. */
    public static Operation loopOperation(Operation body, int repetitions) {
        return loopOperation(body, repetitions, null);
    }

    /** The same, with what may be left out, each null for its default: {@code strategy}. */
    public static Operation loopOperation(Operation body, int repetitions, LoopStrategy strategy) {
        return new Operation(QraceControlApi.operationLoop(body.getHandle(), repetitions, toNumber(strategy)));
    }

    /** An operation whose amplitude goes up by {@code step} with each pass of the loop it is in. */
    public static Operation steppedOperation(Operation operation, double step) {
        return new Operation(QraceControlApi.operationStepped(operation.getHandle(), step));
    }

    /** Does an operation if the measurements with the labels came to 1. */
    public static Operation conditionalOperation(Operation body, String feedbackTriggerLabel) {
        return conditionalOperation(body, feedbackTriggerLabel, null, null);
    }

    /**
     * The same, with what may be left out, each null for its default: {@code otherFeedbackTriggerLabels},
     * {@code feedbackTriggerOperator}.
     */
    public static Operation conditionalOperation(Operation body, String feedbackTriggerLabel,
            List<String> otherFeedbackTriggerLabels, TriggerOperator feedbackTriggerOperator) {
        return new Operation(QraceControlApi.operationConditional(
            body.getHandle(), toLabels(feedbackTriggerLabel, otherFeedbackTriggerLabels),
            toNumber(feedbackTriggerOperator)));
    }

    /** A schedule done as one operation. */
    public static Operation schedule(Schedule schedule) {
        return new Operation(QraceControlApi.operationSchedule(schedule.getHandle()));
    }

    private static QraceControlOperation makeGate(QraceControlGate gate, List<String> qubits, Map<String, Object> deviceOverrides) {
        return QraceControlApi.operationGate(gate, toTexts(qubits), toOverrides(deviceOverrides));
    }

    /** Each override as the C ABI takes it: a number, a text or a truth value. */
    private static QraceControlDeviceOverride[] toOverrides(Map<String, Object> overrides) {
        List<QraceControlDeviceOverride> written = new ArrayList<>();
        if (overrides != null) {
            overrides.forEach((name, value) -> written.add(toOverride(name, value)));
        }
        return written.toArray(QraceControlDeviceOverride[]::new);
    }

    private static QraceControlDeviceOverride toOverride(String name, Object value) {
        checkTexts(name);
        return switch (value) {
            case Number number ->
                new QraceControlDeviceOverride(name, QraceControlOverrideKind.NUMBER.value, number.doubleValue(), null, false);
            case String text -> {
                checkTexts(text);
                yield new QraceControlDeviceOverride(name, QraceControlOverrideKind.TEXT.value, 0, text, false);
            }
            case Boolean flag -> new QraceControlDeviceOverride(name, QraceControlOverrideKind.FLAG.value, 0, null, flag);
            case null, default -> throw new IllegalArgumentException(
                "the override '" + name + "' is a number, a text or a truth value, and not " + value);
        };
    }

    /**
     * The number the C ABI has for a choice, or 0, which is its default, for none. The choices of each enum
     * above are in the order of those numbers, from 1.
     */
    static long toNumber(Enum<?> choice) {
        return choice == null ? 0 : choice.ordinal() + 1;
    }

    private static double orZero(Double value) {
        return value == null ? 0 : value;
    }

    private static QraceControlComplex toLayer(Complex value) {
        return new QraceControlComplex(value.real(), value.imaginary());
    }

    private static double[] toArray(List<Double> values) {
        return values == null ? new double[0] : values.stream().mapToDouble(Double::doubleValue).toArray();
    }

    private static String[] toNames(Map<String, Double> factors) {
        return toTexts(factors.keySet());
    }

    /** The factors in the order of {@link #toNames}. */
    private static double[] toFactors(Map<String, Double> factors) {
        return toArray(List.copyOf(factors.values()));
    }

    private static String[] toLabels(String first, List<String> others) {
        List<String> labels = new ArrayList<>(List.of(first));
        if (others != null) {
            labels.addAll(others);
        }
        return toTexts(labels);
    }

    private static String[] toTexts(Collection<String> texts) {
        String[] checked = texts.toArray(String[]::new);
        checkTexts(checked);
        return checked;
    }

    /** Refuses a text with a zero character, at which C would end it. One that is left out is null. */
    private static void checkTexts(String... texts) {
        for (String text : texts) {
            Arguments.checkOptionalText(text, "a text of an operation");
        }
    }
}
