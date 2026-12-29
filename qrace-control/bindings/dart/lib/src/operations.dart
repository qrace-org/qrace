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

import 'generated/qrace_control/api.dart' as layer;
import 'generated/qrace_control/enums.dart';
import 'generated/qrace_control/handles.dart' as handles;
import 'generated/qrace_control/structs.dart' as structs;
import 'results.dart';
import 'schedule.dart';

/// An operation of a schedule: a gate, a pulse-level operation or control flow, which a `ScheduleBuilder` places.
///
/// Each is checked as it is made. Durations are in seconds, angles and phases in degrees, frequencies in hertz, and
/// amplitudes fractions of the output's full scale. A `clock` left out is that of the operation. `deviceOverrides`
/// replace values of the device configuration for one gate, as `{'amp180': 0.2}`.
final class Operation {
  Operation._(this._handle);

  factory Operation.x({required String qubit, Map<String, Object> deviceOverrides = const {}}) =>
      _makeGate(Gate.x, [qubit], deviceOverrides);

  factory Operation.y({required String qubit, Map<String, Object> deviceOverrides = const {}}) =>
      _makeGate(Gate.y, [qubit], deviceOverrides);

  factory Operation.x90({required String qubit, Map<String, Object> deviceOverrides = const {}}) =>
      _makeGate(Gate.x90, [qubit], deviceOverrides);

  factory Operation.y90({required String qubit, Map<String, Object> deviceOverrides = const {}}) =>
      _makeGate(Gate.y90, [qubit], deviceOverrides);

  factory Operation.z({required String qubit, Map<String, Object> deviceOverrides = const {}}) =>
      _makeGate(Gate.z, [qubit], deviceOverrides);

  factory Operation.z90({required String qubit, Map<String, Object> deviceOverrides = const {}}) =>
      _makeGate(Gate.z90, [qubit], deviceOverrides);

  factory Operation.s({required String qubit, Map<String, Object> deviceOverrides = const {}}) =>
      _makeGate(Gate.s, [qubit], deviceOverrides);

  factory Operation.sDagger({required String qubit, Map<String, Object> deviceOverrides = const {}}) =>
      _makeGate(Gate.sDagger, [qubit], deviceOverrides);

  factory Operation.t({required String qubit, Map<String, Object> deviceOverrides = const {}}) =>
      _makeGate(Gate.t, [qubit], deviceOverrides);

  factory Operation.tDagger({required String qubit, Map<String, Object> deviceOverrides = const {}}) =>
      _makeGate(Gate.tDagger, [qubit], deviceOverrides);

  factory Operation.h({required List<String> qubits, Map<String, Object> deviceOverrides = const {}}) =>
      _makeGate(Gate.h, qubits, deviceOverrides);

  factory Operation.reset({required List<String> qubits, Map<String, Object> deviceOverrides = const {}}) =>
      _makeGate(Gate.reset, qubits, deviceOverrides);

  factory Operation.cz({
    required String control,
    required String target,
    Map<String, Object> deviceOverrides = const {},
  }) => _makeGate(Gate.cz, [control, target], deviceOverrides);

  factory Operation.cnot({
    required String control,
    required String target,
    Map<String, Object> deviceOverrides = const {},
  }) => _makeGate(Gate.cnot, [control, target], deviceOverrides);

  factory Operation.rxy({
    required double theta,
    required double phi,
    required String qubit,
    Map<String, Object> deviceOverrides = const {},
  }) => Operation._(layer.operationRxy(theta, phi, qubit, _makeOverrides(deviceOverrides)));

  factory Operation.rz({
    required double theta,
    required String qubit,
    Map<String, Object> deviceOverrides = const {},
  }) => Operation._(layer.operationRz(theta, qubit, _makeOverrides(deviceOverrides)));

  factory Operation.measure({
    required List<String> qubits,
    String? acqLabel,
    String? acqProtocol,
    bool averageSegmentRepetitions = true,
    String? feedbackTriggerLabel,
    Map<String, Object> deviceOverrides = const {},
  }) => Operation._(
    layer.operationMeasure(
      qubits,
      acqLabel,
      acqProtocol,
      averageSegmentRepetitions,
      feedbackTriggerLabel,
      _makeOverrides(deviceOverrides),
    ),
  );

  factory Operation.conditionalReset({
    required String qubit,
    String? acqLabel,
    bool averageSegmentRepetitions = true,
  }) => Operation._(layer.operationConditionalReset(qubit, acqLabel, averageSegmentRepetitions));

  factory Operation.idlePulse({required double duration}) => Operation._(layer.operationIdlePulse(duration));

  /// [amplitude] is that of the I path, and [amplitudeQ] that of the Q path.
  factory Operation.squarePulse({
    required double amplitude,
    double amplitudeQ = 0,
    required double duration,
    required String port,
    String? clock,
    double phase = 0,
  }) {
    final complex = structs.Complex(re: amplitude, im: amplitudeQ);
    return Operation._(layer.operationSquarePulse(complex, duration, port, clock, phase));
  }

  factory Operation.dragPulse({
    required double amplitude,
    required double beta,
    required double duration,
    required String port,
    required String clock,
    double? sigma,
    double phase = 0,
  }) => Operation._(layer.operationDragPulse(amplitude, beta, duration, port, clock, sigma, phase));

  factory Operation.gaussPulse({
    required double amplitude,
    required double duration,
    required String port,
    String? clock,
    double? sigma,
    double phase = 0,
  }) => Operation._(layer.operationGaussPulse(amplitude, duration, port, clock, sigma, phase));

  factory Operation.rampPulse({
    required double amplitude,
    required double duration,
    required String port,
    String? clock,
    double phase = 0,
  }) => Operation._(layer.operationRampPulse(amplitude, duration, port, clock, phase));

  factory Operation.softSquarePulse({
    required double amplitude,
    required double duration,
    required String port,
    String? clock,
    double phase = 0,
  }) => Operation._(layer.operationSoftSquarePulse(amplitude, duration, port, clock, phase));

  factory Operation.numericalPulse({
    required List<IqPoint> samples,
    required List<double> tSamples,
    required String port,
    String? clock,
    IqPoint amplitude = (i: 1, q: 0),
    Interpolation interpolation = Interpolation.linear,
    double phase = 0,
  }) => Operation._(
    layer.operationNumericalPulse(
      [for (final sample in samples) structs.Complex(re: sample.i, im: sample.q)],
      tSamples,
      port,
      clock,
      structs.Complex(re: amplitude.i, im: amplitude.q),
      interpolation.value,
      phase,
    ),
  );

  factory Operation.voltageOffset({
    required double offsetPathI,
    required double offsetPathQ,
    required String port,
    String? clock,
  }) => Operation._(layer.operationVoltageOffset(offsetPathI, offsetPathQ, port, clock));

  factory Operation.shiftClockPhase({required double phaseShift, required String clock}) =>
      Operation._(layer.operationShiftClockPhase(phaseShift, clock));

  factory Operation.setClockPhase({required double phase, required String clock}) =>
      Operation._(layer.operationSetClockPhase(phase, clock));

  factory Operation.resetClockPhase({required String clock}) =>
      Operation._(layer.operationResetClockPhase(clock));

  factory Operation.setClockFrequency({required String clock, double? frequency}) =>
      Operation._(layer.operationSetClockFrequency(clock, frequency));

  factory Operation.readClockPhase({required String clock, required String reading}) =>
      Operation._(layer.operationReadClockPhase(clock, reading));

  factory Operation.shiftClockPhaseByReadings({
    required String clock,
    required double phaseShift,
    required Map<String, double> readings,
  }) => Operation._(
    layer.operationShiftClockPhaseByReadings(phaseShift, clock, [...readings.keys], [...readings.values]),
  );

  factory Operation.setClockPhaseByReadings({
    required String clock,
    required double phase,
    required Map<String, double> readings,
  }) => Operation._(
    layer.operationSetClockPhaseByReadings(phase, clock, [...readings.keys], [...readings.values]),
  );

  factory Operation.stretchDelay({required double duration, required Map<String, double> stretches}) =>
      Operation._(layer.operationStretchDelay(duration, [...stretches.keys], [...stretches.values]));

  factory Operation.synchronize() => Operation._(layer.operationSynchronize());

  factory Operation.iqIntegration({
    required String port,
    required String clock,
    required String acqLabel,
    double? duration,
    List<double> weightsA = const [],
    List<double> weightsB = const [],
    bool averageSegmentRepetitions = true,
  }) => Operation._(
    layer.operationIqIntegration(
      port,
      clock,
      duration,
      acqLabel,
      weightsA,
      weightsB,
      averageSegmentRepetitions,
    ),
  );

  factory Operation.thresholdedIqIntegration({
    required String port,
    required String clock,
    required double duration,
    required String acqLabel,
    double acqRotation = 0,
    double acqThreshold = 0,
    bool averageSegmentRepetitions = true,
    String? feedbackTriggerLabel,
  }) => Operation._(
    layer.operationThresholdedIqIntegration(
      port,
      clock,
      duration,
      acqLabel,
      acqRotation,
      acqThreshold,
      averageSegmentRepetitions,
      feedbackTriggerLabel,
    ),
  );

  factory Operation.trace({
    required double duration,
    required String port,
    required String clock,
    required String acqLabel,
  }) => Operation._(layer.operationTrace(duration, port, clock, acqLabel));

  factory Operation.triggerCount({
    required String port,
    required String clock,
    required double duration,
    required String acqLabel,
    bool averageSegmentRepetitions = true,
    double fineStartDelay = 0,
    double fineEndDelay = 0,
  }) => Operation._(
    layer.operationTriggerCount(
      port,
      clock,
      duration,
      acqLabel,
      averageSegmentRepetitions,
      fineStartDelay,
      fineEndDelay,
    ),
  );

  factory Operation.triggerCountDistribution({
    required String port,
    required String clock,
    required double duration,
    required String acqLabel,
    double fineStartDelay = 0,
    double fineEndDelay = 0,
  }) => Operation._(
    layer.operationTriggerCountDistribution(port, clock, duration, acqLabel, fineStartDelay, fineEndDelay),
  );

  factory Operation.thresholdedTriggerCount({
    required String port,
    required String clock,
    required double duration,
    required int threshold,
    required String acqLabel,
    TriggerCondition feedbackTriggerCondition = TriggerCondition.greaterThanEqualTo,
    bool averageSegmentRepetitions = true,
    String? feedbackTriggerLabel,
  }) => Operation._(
    layer.operationThresholdedTriggerCount(
      port,
      clock,
      duration,
      threshold,
      feedbackTriggerCondition.value,
      acqLabel,
      averageSegmentRepetitions,
      feedbackTriggerLabel,
    ),
  );

  factory Operation.timetag({
    required double duration,
    required String port,
    required String acqLabel,
    String? clock,
    bool averageSegmentRepetitions = true,
    TimeSource timeSource = TimeSource.first,
    TimeRef timeRef = TimeRef.start,
    String? timeRefPort,
    double fineStartDelay = 0,
    double fineEndDelay = 0,
  }) => Operation._(
    layer.operationTimetag(
      duration,
      port,
      clock,
      acqLabel,
      averageSegmentRepetitions,
      timeSource.value,
      timeRef.value,
      timeRefPort,
      fineStartDelay,
      fineEndDelay,
    ),
  );

  factory Operation.timetagTrace({
    required double duration,
    required String port,
    required String acqLabel,
    String? clock,
    TimeRef timeRef = TimeRef.start,
    String? timeRefPort,
    double fineStartDelay = 0,
    double fineEndDelay = 0,
  }) => Operation._(
    layer.operationTimetagTrace(
      duration,
      port,
      clock,
      acqLabel,
      timeRef.value,
      timeRefPort,
      fineStartDelay,
      fineEndDelay,
    ),
  );

  factory Operation.markerPulse({
    required double duration,
    required String port,
    String? clock,
    double fineStartDelay = 0,
    double fineEndDelay = 0,
  }) => Operation._(layer.operationMarkerPulse(duration, port, clock, fineStartDelay, fineEndDelay));

  factory Operation.timestamp({required String port, String? clock}) =>
      Operation._(layer.operationTimestamp(port, clock));

  /// [body] done [repetitions] times.
  factory Operation.loop({required Operation body, required int repetitions, LoopStrategy? strategy}) =>
      Operation._(layer.operationLoop(body._handle, repetitions, strategy?.value ?? 0));

  /// A pulse whose amplitude goes up by [step] at each pass of the loop that holds it.
  factory Operation.stepped({required Operation operation, required double step}) =>
      Operation._(layer.operationStepped(operation._handle, step));

  /// [body] done if the trigger of the labels says so.
  factory Operation.conditional({
    required Operation body,
    required String feedbackTriggerLabel,
    List<String> otherFeedbackTriggerLabels = const [],
    TriggerOperator feedbackTriggerOperator = TriggerOperator.or,
  }) {
    final labels = [feedbackTriggerLabel, ...otherFeedbackTriggerLabels];
    return Operation._(layer.operationConditional(body._handle, labels, feedbackTriggerOperator.value));
  }

  /// A whole schedule done as one operation.
  factory Operation.schedule(Schedule schedule) =>
      Operation._(layer.operationSchedule(getScheduleHandle(schedule)));

  final handles.Operation _handle;
}

/// Gives what the library knows the operation by.
handles.Operation getOperationHandle(Operation operation) => operation._handle;

Operation _makeGate(Gate gate, List<String> qubits, Map<String, Object> deviceOverrides) =>
    Operation._(layer.operationGate(gate, qubits, _makeOverrides(deviceOverrides)));

List<structs.DeviceOverride> _makeOverrides(Map<String, Object> deviceOverrides) {
  return [
    for (final MapEntry(key: name, :value) in deviceOverrides.entries)
      switch (value) {
        bool flag => structs.DeviceOverride(name: name, kind: OverrideKind.flag.value, flag: flag),
        String text => structs.DeviceOverride(name: name, kind: OverrideKind.text.value, text: text),
        num number => structs.DeviceOverride(
          name: name,
          kind: OverrideKind.number.value,
          number: number.toDouble(),
        ),
        _ => throw ArgumentError.value(value, name, 'an override is a number, a text or a truth value'),
      },
  ];
}
