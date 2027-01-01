// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2027
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

/// An app that uses each shared library of the Dart packages once. check-flutter.sh gives it its documents in the
/// environment, as an app for macOS may not read the files of others.
library;

import 'dart:io';

import 'package:qrace/qrace.dart';
import 'package:qrace_control/qrace_control.dart' show Chip, DeviceConfig;
import 'package:qrace_tuner/qrace_tuner.dart' show NodeConfig;

Future<void> main() async {
  // An app goes on after an error, unless it is told to end.
  try {
    await useLibraries(Platform.environment);
    exit(0);
  } on Object catch (error) {
    stderr.writeln(error);
    exit(1);
  }
}

/// Simulates a circuit, and reads a document with each of the other libraries.
Future<void> useLibraries(Map<String, String> documents) async {
  final circuit = QuantumCircuit(1, 1)
    ..x(0)
    ..measure([0], [0]);
  final result = await simulate(circuit, shots: 100);
  DeviceConfig.fromJson(documents['DEVICE']!);
  Chip.fromToml(documents['CHIP']!);
  NodeConfig.fromToml(documents['NODES']!);
  stdout.writeln('Counts: ${result.getCounts()}');
}
