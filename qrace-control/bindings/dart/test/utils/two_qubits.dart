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

/// A chip of two transmons, with what goes with it.
library;

import 'package:qrace_control/qrace_control.dart';

/// Puts a qubit in 1 and reads it.
const one = '''
  OPENQASM 3;
  include "stdgates.inc";
  qubit q;
  bit c;
  reset q;
  x q;
  c = measure q;
''';

final device = DeviceConfig.fromFile(getPath('device.json'));
final hardware = HardwareConfig.fromFile(getPath('hardware.json'));

/// Gives the path of a file of the example the chip is from.
String getPath(String file) => '../../crates/twin/twin/examples/data/$file';

/// Compiles a program into the instructions of its only cluster.
Future<ClusterInstructions> compileTwoQubits(
  String program, {
  int repetitions = 1,
  Map<String, Object> inputs = const {},
}) async {
  final compiled = await compile(
    program,
    device: device,
    hardware: hardware,
    repetitions: repetitions,
    inputs: inputs,
  );
  return compiled.clusters['cluster']!;
}

/// Starts a twin of the chip.
Future<Twin> startTwoQubits({int? seed, Map<int, ModuleType> modules = const {}}) {
  final chip = Chip.fromFile(getPath('chip.toml'));
  final wiring = Wiring.fromFile(getPath('wiring.toml'));
  return Twin.start(chip, wiring, seed: seed, modules: modules);
}

/// Runs a program on a twin of its own.
Future<Map<String, AcquisitionResult>> runOnTwin(String program, int repetitions) async {
  final instructions = await compileTwoQubits(program, repetitions: repetitions);
  final twin = await startTwoQubits(seed: 7);
  final cluster = await Cluster.connect(twin.clusterAddress);
  final results = await cluster.run(instructions);
  await cluster.close();
  await twin.stop();
  return results;
}
