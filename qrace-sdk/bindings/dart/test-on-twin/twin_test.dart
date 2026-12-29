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

import 'dart:io';
import 'dart:math';

import 'package:qrace/qrace.dart';
import 'package:qrace_control/qrace_control.dart';

const _shots = 500;

/// The most shots that may differ: the gates and the readout are as good as a chip's.
const _maxDifference = _shots ~/ 10;

const _programs = {
  'bell pair': 'h q[0]; cx q[0], q[1]; c = measure q;',
  'bell pair on the x axis': 'h q[0]; cx q[0], q[1]; h q; c = measure q;',
  'search': 'h q; x q[0]; cz q[0], q[1]; x q[0]; h q; x q; cz q[0], q[1]; x q; h q; c = measure q;',
  'gate on a measured bit': 'h q[0]; c[0] = measure q[0]; if (c[0]) { x q[1]; } c[1] = measure q[1];',
};

/// A circuit gives the same counts simulated and on qrace-control's twin of a chip.
Future<void> main() async {
  for (final MapEntry(key: name, value: statements) in _programs.entries) {
    final circuit = QuantumCircuit.fromQasm('include "stdgates.inc"; qubit[2] q; bit[2] c; $statements');

    final simulated = (await simulate(circuit, shots: _shots, seed: 1)).getCounts();
    final measured = await _runOnTwin(circuit);

    final difference = _countDifferingShots(simulated, measured);
    if (difference > _maxDifference) {
      throw StateError('$name: $difference shots differ, of $simulated and $measured');
    }
    print('  ok: $name, $measured');
  }
}

/// Fits a circuit to the chip, runs it there, and counts what it measured.
Future<Map<String, int>> _runOnTwin(QuantumCircuit circuit) async {
  final target = Target.fromDeviceConfig(File('device.json').readAsStringSync());
  final fitted = (await transpile(circuit, target)).circuit;

  final compiled = await compile(
    fitted.toQasm(),
    device: DeviceConfig.fromFile('device.json'),
    hardware: HardwareConfig.fromFile('hardware.json'),
    repetitions: _shots,
  );
  final twin = await Twin.start(Chip.fromFile('chip.toml'), Wiring.fromFile('wiring.toml'), seed: 7);
  try {
    final cluster = await Cluster.connect(twin.clusterAddress);
    final results = await cluster.run(compiled.clusters['cluster']!);
    await cluster.close();
    return getCountsOfShots(fitted, {
      for (final MapEntry(key: bit, value: result) in results.entries)
        if (result.values case Thresholded(:final bits)) bit: bits,
    });
  } finally {
    await twin.stop();
  }
}

/// Counts the shots of one run that would need another value for its counts to be the other's.
int _countDifferingShots(Map<String, int> counts, Map<String, int> others) => counts.entries
    .map((entry) => max(entry.value - (others[entry.key] ?? 0), 0))
    .fold(0, (sum, difference) => sum + difference);
