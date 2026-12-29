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

/// Compiles a schedule for a cluster, runs it and prints what each acquisition measured.
///
///     dart run example/run_schedule.dart ADDRESS SCHEDULE HARDWARE [DEVICE]
///
/// The schedule is a timed schedule. With a device configuration as a last argument it is a schedule of gates. The
/// files of crates/interface/rust/examples/data are such: schedule.json or gates.json, hardware_config.json and
/// device_config.yaml.
library;

import 'dart:io';

import 'package:qrace_control/qrace_control.dart';

Future<void> main(List<String> arguments) async {
  if (arguments.length < 3 || arguments.length > 4) {
    stderr.writeln('usage: run_schedule.dart ADDRESS SCHEDULE HARDWARE [DEVICE]');
    exit(64);
  }
  final [address, schedulePath, hardwarePath, ...devicePaths] = arguments;
  final timed = devicePaths.isEmpty
      ? TimedSchedule.fromFile(schedulePath)
      : await compileToDevice(Schedule.fromFile(schedulePath), DeviceConfig.fromFile(devicePaths.first));
  final compiled = await compileTimedSchedule(timed, hardware: HardwareConfig.fromFile(hardwarePath));

  final cluster = await Cluster.connect(address);
  final results = await cluster.run(compiled.clusters.values.single);
  await cluster.close();

  for (final MapEntry(key: label, value: result) in results.entries) {
    final values = switch (result.values) {
      Thresholded(:final bits) => bits,
      IqPoints(:final points) => points,
      TriggerCounts(:final counts) => counts,
      TriggerDistribution(:final occurrences) => occurrences,
      TriggerTimes(:final times) => times,
      TimeTraces(:final windows) => windows,
    };
    print('$label: $values');
  }
}
