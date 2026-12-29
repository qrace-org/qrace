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

import 'configuration.dart';
import 'compiler.dart';
import 'document.dart';
import 'generated/qrace_control/api.dart' as layer;
import 'generated/qrace_control/enums.dart';
import 'generated/qrace_control/handles.dart' as handles;
import 'generated/qrace_control/structs.dart' as structs;
import 'operations.dart';

/// A schedule of gates and pulse-level operations: what a [ScheduleBuilder] builds, or what is read from its JSON.
final class Schedule {
  Schedule._(this._handle);

  /// Reads a file whose name ends in `.json`, `.yaml` or `.yml`.
  factory Schedule.fromFile(String path) => Schedule._read(readDocument(path));

  factory Schedule.fromJson(String text) => Schedule._read((text: text, format: Format.json));

  factory Schedule._read(Document document) => Schedule._(layer.scheduleRead(document.text, document.format));

  final handles.Schedule _handle;

  /// A copy that is run [repetitions] times, at least once.
  Schedule withRepetitions(int repetitions) => Schedule._(
    layer.scheduleWithRepetitions(_handle, RangeError.checkNotNegative(repetitions, 'repetitions')),
  );

  /// Gives the schedule as the text of JSON.
  String toJson() => layer.scheduleToJson(_handle)!;
}

/// Converts an OpenQASM 3 program to a schedule of gates, run [repetitions] times, which [compileToDevice] takes.
/// A `durationof` or a `stretch` of gates needs the [device].
Future<Schedule> convertToSchedule(
  String program, {
  int repetitions = 1,
  Map<String, Object> inputs = const {},
  Map<String, String> includes = const {},
  double? timeStep,
  int? maxOperations,
  LoopStrategy? loopStrategy,
  DeviceConfig? device,
}) async {
  final options = makeOptions(inputs, includes, timeStep, maxOperations, loopStrategy);
  if (device != null) {
    layer.conversionOptionsSetDevice(options, getDeviceHandle(device));
  }
  return Schedule._(await layer.convertToSchedule(program, options)).withRepetitions(repetitions);
}

/// A schedule compiled for a device: its pulses and acquisitions, each at its time.
final class TimedSchedule {
  TimedSchedule._(this._handle);

  /// Reads a file whose name ends in `.json`, `.yaml` or `.yml`.
  factory TimedSchedule.fromFile(String path) => TimedSchedule._read(readDocument(path));

  factory TimedSchedule.fromJson(String text) => TimedSchedule._read((text: text, format: Format.json));

  factory TimedSchedule._read(Document document) =>
      TimedSchedule._(layer.timedScheduleRead(document.text, document.format));

  final handles.TimedSchedule _handle;

  /// Gives the schedule as the text of JSON.
  String toJson() => layer.timedScheduleToJson(_handle)!;
}

/// One more place an operation may go: [relTime] seconds from the point [refPt] of the operation labelled
/// [refSchedulable], or from the start of the schedule, to its own point [refPtNew]. The operation starts at the
/// latest of its places.
final class TimingConstraint {
  const TimingConstraint({this.relTime = 0, this.refSchedulable, this.refPt, this.refPtNew});

  final double relTime;
  final String? refSchedulable;
  final ReferencePoint? refPt;
  final ReferencePoint? refPtNew;
}

/// Places operations, each against another, and builds a [Schedule] of them.
final class ScheduleBuilder {
  /// [clocks] are frequencies by the name of a clock, in place of those of the device configuration. A schedule
  /// with a [duration], in seconds, lasts that long.
  ScheduleBuilder({
    String name = '',
    int repetitions = 1,
    Map<String, double> clocks = const {},
    double? duration,
  }) : _handle = layer.scheduleBuilderNew(name, repetitions) {
    clocks.forEach((clock, frequency) => layer.scheduleBuilderSetClock(_handle, clock, frequency));
    if (duration != null) {
      layer.scheduleBuilderSetDuration(_handle, duration);
    }
  }

  final handles.ScheduleBuilder _handle;

  /// Adds an operation [relTime] seconds after the operation labelled [refOp], or after the one added before it.
  /// [refPt] is the point of that one, its end if left out, and [refPtNew] the point of this one, its start if left
  /// out.
  void add(
    Operation operation, {
    String? label,
    double relTime = 0,
    String? refOp,
    ReferencePoint? refPt,
    ReferencePoint? refPtNew,
    List<TimingConstraint> timingConstraints = const [],
  }) {
    final placement = structs.Placement(
      label: label,
      relTime: relTime,
      refOp: refOp,
      refPt: refPt?.value ?? 0,
      refPtNew: refPtNew?.value ?? 0,
    );
    final constraints = [
      for (final constraint in timingConstraints)
        structs.TimingConstraint(
          relTime: constraint.relTime,
          refSchedulable: constraint.refSchedulable,
          refPt: constraint.refPt?.value ?? 0,
          refPtNew: constraint.refPtNew?.value ?? 0,
        ),
    ];
    layer.scheduleBuilderAdd(_handle, getOperationHandle(operation), placement, constraints);
  }

  /// Gives the schedule of the operations added so far, checked.
  Schedule build() => Schedule._(layer.scheduleBuilderBuild(_handle));
}

/// Compiles a schedule of gates into a [TimedSchedule] for a device, off the event loop.
Future<TimedSchedule> compileToDevice(Schedule schedule, DeviceConfig device) async {
  return TimedSchedule._(await layer.compileToDevice(schedule._handle, getDeviceHandle(device)));
}

/// Gives what the library knows the schedule by.
handles.Schedule getScheduleHandle(Schedule schedule) => schedule._handle;

/// Gives what the library knows the timed schedule by.
handles.TimedSchedule getTimedScheduleHandle(TimedSchedule schedule) => schedule._handle;
