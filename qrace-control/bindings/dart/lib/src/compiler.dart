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
import 'generated/qrace_control/api.dart' as layer;
import 'generated/qrace_control/enums.dart';
import 'input.dart';
import 'schedule.dart';

/// A program as instructions, for every cluster it runs on.
final class CompiledInstructions {
  const CompiledInstructions._(this.clusters, this.generic);

  /// The instructions of each cluster, by its name in the hardware configuration.
  final Map<String, ClusterInstructions> clusters;

  /// What to set the local oscillators outside the clusters to, by name: `lo0.frequency`, in hertz, or
  /// `lo0.power`.
  final Map<String, double> generic;
}

/// Compiles an OpenQASM 3 program for a chip and the clusters that are wired to it, off the event loop. What it
/// gives is run with `Cluster.run`.
///
/// The program is run [repetitions] times. [inputs] are the values of its inputs by name, each a `bool`, an
/// `int`, a `double` or a list; a duration is in seconds. [includes] are the texts of the files it includes, by
/// the name it includes them as. [timeStep] is how long `1dt` is, in seconds. A program of more than
/// [maxOperations] operations is refused.
Future<CompiledInstructions> compile(
  String program, {
  required DeviceConfig device,
  required HardwareConfig hardware,
  int repetitions = 1,
  Map<String, Object> inputs = const {},
  Map<String, String> includes = const {},
  double? timeStep,
  int? maxOperations,
  LoopStrategy? loopStrategy,
}) async {
  final options = makeOptions(inputs, includes, timeStep, maxOperations, loopStrategy);
  final compiled = await layer.compile(
    program,
    getDeviceHandle(device),
    getHardwareHandle(hardware),
    repetitions,
    options,
  );
  return CompiledInstructions._(_readClusters(compiled), _readGeneric(compiled));
}

/// Compiles a timed schedule for the clusters of a hardware configuration, as [compile] does a program.
Future<CompiledInstructions> compileTimedSchedule(
  TimedSchedule schedule, {
  required HardwareConfig hardware,
}) async {
  final compiled = await layer.qbloxCompile(getTimedScheduleHandle(schedule), getHardwareHandle(hardware));
  return CompiledInstructions._(_readClusters(compiled), _readGeneric(compiled));
}

/// Copies the options of a compilation into the library.
layer.ConversionOptions makeOptions(
  Map<String, Object> inputs,
  Map<String, String> includes,
  double? timeStep,
  int? maxOperations, [
  LoopStrategy? loopStrategy,
]) {
  final options = layer.conversionOptionsNew();
  inputs.forEach((name, value) => addInput(options, name, value));
  includes.forEach((name, text) => layer.conversionOptionsAddInclude(options, name, text));
  if (timeStep != null) {
    layer.conversionOptionsSetTimeStep(options, timeStep);
  }
  if (loopStrategy != null) {
    layer.conversionOptionsSetLoopStrategy(options, loopStrategy.value);
  }
  if (maxOperations != null) {
    layer.conversionOptionsSetMaxOperations(
      options,
      RangeError.checkNotNegative(maxOperations, 'maxOperations'),
    );
  }
  return options;
}

/// Takes the instructions of each cluster, by its name.
Map<String, ClusterInstructions> _readClusters(layer.CompiledInstructions compiled) {
  final clusters = <String, ClusterInstructions>{};
  for (var index = 0; index < layer.compiledInstructionsGetNameCount(compiled); index++) {
    final name = layer.compiledInstructionsGetName(compiled, index)!;
    clusters[name] = makeInstructions(layer.compiledInstructionsGetCluster(compiled, name));
  }
  return clusters;
}

/// Copies the settings of the instruments outside the clusters, by name.
Map<String, double> _readGeneric(layer.CompiledInstructions compiled) {
  final settings = <String, double>{};
  for (var index = 0; index < layer.compiledInstructionsGetGenericCount(compiled); index++) {
    final setting = layer.compiledInstructionsGetGeneric(compiled, index);
    settings[setting.name!] = setting.value;
  }
  return settings;
}
