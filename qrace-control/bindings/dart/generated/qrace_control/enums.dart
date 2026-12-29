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
//
// Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

/// How an acquisition was made.
enum AcquisitionProtocol {
  ssbIntegrationComplex(0),
  numericalSeparatedWeightedIntegration(1),
  thresholdedIqIntegration(2),
  trace(3),
  triggerCount(4),
  thresholdedTriggerCount(5),
  timetag(6),
  timetagTrace(7);

  const AcquisitionProtocol(this.value);

  final int value;

  static AcquisitionProtocol read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no AcquisitionProtocol: it is of another version'),
    );
  }
}

/// What repeating the schedule did to an acquisition.
enum BinMode {
  average(0),
  append(1),
  distribution(2);

  const BinMode(this.value);

  final int value;

  static BinMode read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no BinMode: it is of another version'),
    );
  }
}

/// How the text of a document is written. Defined alike in `qrace_twin.h`.
enum Format {
  json(0),
  yaml(1),
  toml(2);

  const Format(this.value);

  final int value;

  static Format read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no Format: it is of another version'),
    );
  }
}

/// A gate that is no more than its qubits, for `qrace_control_operation_gate`.
enum Gate {
  /// On one qubit, as each up to `QRACE_CONTROL_GATE_T_DAGGER`.
  x(1),
  y(2),
  x90(3),
  y90(4),
  z(5),
  z90(6),
  s(7),
  sDagger(8),
  t(9),
  tDagger(10),
  /// On one qubit or more, as `QRACE_CONTROL_GATE_RESET`.
  h(11),
  /// Waits for the qubits to relax.
  reset(12),
  /// On a control and a target qubit, in that order, as `QRACE_CONTROL_GATE_CNOT`.
  cz(13),
  cnot(14);

  const Gate(this.value);

  final int value;

  static Gate read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no Gate: it is of another version'),
    );
  }
}

/// How a numerical pulse's samples become samples on the instrument's time grid. 0 is
/// `QRACE_CONTROL_INTERPOLATION_LINEAR`.
enum Interpolation {
  linear(1),
  nearest(2),
  zero(3),
  slinear(4),
  quadratic(5),
  cubic(6);

  const Interpolation(this.value);

  final int value;

  static Interpolation read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no Interpolation: it is of another version'),
    );
  }
}

/// How a loop is run. 0 is the default, which writes it out unless it is told otherwise.
enum LoopStrategy {
  /// The instrument runs the loop: its program has the body once.
  realtime(1),
  /// The body is written out in the timed schedule, pass after pass.
  unrolled(2);

  const LoopStrategy(this.value);

  final int value;

  static LoopStrategy read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no LoopStrategy: it is of another version'),
    );
  }
}

/// A setting of a module that is one number. The index says which output, input or oscillator.
enum ModuleParameter {
  /// Decibels, a whole even number. RF modules only.
  outputAttenuation(1),
  /// Decibels, a whole even number. RF readout modules only.
  inputAttenuation(2),
  /// Decibels, a whole number. Baseband readout modules only.
  inputGain(3),
  /// Volts, on a baseband module's output.
  dacOffset(4),
  /// Millivolts, on one path of an RF module's output: index 0 and 1 are output 0.
  outputAmplifierOffset(5),
  /// Volts, on a readout module's input.
  inputOffset(6),
  /// Hertz, a whole number. RF modules only. A control module has oscillator 0 for output 0
  /// and 1 for output 1; a readout module has only oscillator 1.
  loFrequency(7),
  /// 1 if the local oscillator is on, else 0. RF modules only.
  loEnabled(8);

  const ModuleParameter(this.value);

  final int value;

  static ModuleParameter read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no ModuleParameter: it is of another version'),
    );
  }
}

/// The type an `output` is declared with, or the type of its elements.
enum OutputType {
  bool_(0),
  int_(1),
  uint(2),
  float(3),
  /// In radians.
  angle(4),
  bit(5);

  const OutputType(this.value);

  final int value;

  static OutputType read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no OutputType: it is of another version'),
    );
  }
}

/// What a device override is.
enum OverrideKind {
  /// `number`.
  number(1),
  /// `text`.
  text(2),
  /// `flag`.
  flag(3);

  const OverrideKind(this.value);

  final int value;

  static OverrideKind read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no OverrideKind: it is of another version'),
    );
  }
}

/// A point of an operation that another is placed against. 0 is the default.
enum ReferencePoint {
  start(1),
  center(2),
  end(3);

  const ReferencePoint(this.value);

  final int value;

  static ReferencePoint read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no ReferencePoint: it is of another version'),
    );
  }
}

/// Where a sequencer is in a run.
enum SequencerStates {
  idle(0),
  armed(1),
  running(2),
  /// The program has ended; the real-time part is still finishing.
  q1Stopped(3),
  stopped(4);

  const SequencerStates(this.value);

  final int value;

  static SequencerStates read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no SequencerStates: it is of another version'),
    );
  }
}

/// How bad a sequencer's flags are.
enum SequencerStatuses {
  okay(0),
  warning(1),
  error(2);

  const SequencerStatuses(this.value);

  final int value;

  static SequencerStatuses read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no SequencerStatuses: it is of another version'),
    );
  }
}

/// The range of a DAC. Its 18 bits are spread over the span, so a narrower span has finer
/// steps.
enum Span {
  /// 0 to 50 mA, on an S4g.
  spanMaxUni(0),
  /// -50 to 50 mA, on an S4g.
  spanMaxBi(1),
  /// -25 to 25 mA, on an S4g.
  spanMinBi(2),
  /// 0 to 4 V, on a D5a.
  span4vUni(3),
  /// -4 to 4 V, on a D5a.
  span4vBi(4),
  /// 0 to 8 V, on a D5a.
  span8vUni(5),
  /// -8 to 8 V, on a D5a.
  span8vBi(6),
  /// -2 to 2 V, on a D5a.
  span2vBi(7);

  const Span(this.value);

  final int value;

  static Span read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no Span: it is of another version'),
    );
  }
}

/// The type of a module of an SPI rack.
enum SpiModuleType {
  /// Four current sources.
  s4g(0),
  /// Sixteen voltage sources.
  d5a(1);

  const SpiModuleType(this.value);

  final int value;

  static SpiModuleType read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no SpiModuleType: it is of another version'),
    );
  }
}

/// What a call came to. Anything but `QRACE_CONTROL_OK` is a failure.
enum Status {
  ok(0),
  /// The instrument could not be reached, or the connection broke.
  connectionError(1),
  /// The instrument did not answer in time.
  timeout(2),
  /// The instrument answered with something its protocol does not allow.
  protocolError(3),
  /// The instrument reported an error of its own.
  instrumentError(4),
  /// The instrument, or something asked of it, is not supported.
  unsupported(5),
  /// The caller passed a value that cannot be used.
  invalidInput(6),
  /// A fault in qrace-control itself.
  internalError(7),
  /// The caller stopped what was being done before it was done.
  stopped(8);

  const Status(this.value);

  final int value;

  static Status read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no Status: it is of another version'),
    );
  }
}

/// What the time of a time tag is counted from. 0 is `QRACE_CONTROL_TIME_REF_START`.
enum TimeRef {
  start(1),
  end(2),
  first(3),
  timestamp(4),
  /// The first trigger on `time_ref_port`.
  port(5);

  const TimeRef(this.value);

  final int value;

  static TimeRef read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no TimeRef: it is of another version'),
    );
  }
}

/// The trigger of a window whose time a time tag is. 0 is `QRACE_CONTROL_TIME_SOURCE_FIRST`.
enum TimeSource {
  first(1),
  second(2),
  last(3);

  const TimeSource(this.value);

  final int value;

  static TimeSource read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no TimeSource: it is of another version'),
    );
  }
}

/// The counts of triggers a thresholded count is 1 for. 0 is
/// `QRACE_CONTROL_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO`.
enum TriggerCondition {
  lessThan(1),
  greaterThanEqualTo(2);

  const TriggerCondition(this.value);

  final int value;

  static TriggerCondition read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no TriggerCondition: it is of another version'),
    );
  }
}

/// Which of the measurements a conditional operation is on came to 1 for it to be done. 0 is
/// `QRACE_CONTROL_TRIGGER_OPERATOR_OR`.
enum TriggerOperator {
  or(1),
  nor(2),
  and(3),
  nand(4),
  xor(5),
  xnor(6);

  const TriggerOperator(this.value);

  final int value;

  static TriggerOperator read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no TriggerOperator: it is of another version'),
    );
  }
}

/// Which arrays of an `QraceControlAcquisitionResult` hold its values.
enum ValuesKind {
  /// Points in the IQ plane: `values` is I and `imaginary` is Q.
  iq(0),
  /// 0 or 1 per value, or the fraction that were 1: `values`.
  thresholded(1),
  /// Counts of triggers: `values`.
  counts(2),
  /// How many repetitions had each count of triggers: `counts` and `occurrences`.
  distribution(3),
  /// Times of time tags, in nanoseconds: `values`.
  times(4),
  /// The times of the triggers of each window, in nanoseconds, one after the other in
  /// `values`: window `k` ends before `trace_ends[k]`.
  timeTraces(5);

  const ValuesKind(this.value);

  final int value;

  static ValuesKind read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no ValuesKind: it is of another version'),
    );
  }
}

