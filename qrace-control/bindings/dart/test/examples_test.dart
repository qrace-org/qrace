// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

// The examples, run as a user runs them, on the emulator.
import 'dart:convert';
import 'dart:io';

import 'utils/checks.dart';
import 'utils/emulator.dart';

const data = '../../crates/interface/rust/examples/data';

Future<void> main() async {
  await test('The examples that use a cluster run', () async {
    await runWithEmulator(['qblox', '--port', '0', '--module', '2=qcm-rf', '--module', '4=qrm-rf'], (
      address,
    ) async {
      final output = await _runExample('run_schedule', [
        address,
        '$data/gates.json',
        '$data/hardware_config.json',
        '$data/device_config.yaml',
      ]);
      expect(output.contains(': ['), output);
    });
    await runWithEmulator(['qblox', '--port', '0'], (address) async {
      final output = await _runExample('run_sequence', [address, '4', '0', '$data/sequence.json']);
      expect(output.contains('Sequencer 0 in slot 4: stopped'), output);
    });
  });

  await test('The example that sets a rack runs', () async {
    await runWithEmulator(['spirack', '--module', '2=s4g'], (port) async {
      final output = await _runExample('set_spi_rack', [port, '2', 'S4g', '0', '1.5e-3']);
      expect(output.contains('dac 0 of module 2: 0.0 A -> 0.001'), output);
    });
  });

  await test('The example that uses a rack and a cluster runs', () async {
    const cluster = [
      'qblox',
      '--port',
      '0',
      '--module',
      '2=qcm-rf',
      '--module',
      '4=qrm-rf',
      '--module',
      '6=qcm',
    ];
    await runWithEmulator(['spirack', '--module', '2=s4g'], (port) async {
      await runWithEmulator(cluster, (address) async {
        final output = await _runExample('run_two_qubits', [
          address,
          port,
          '2',
          '$data/two_qubits.qasm',
          '$data/two_qubits_device_config.json',
          '$data/two_qubits_hardware_config.json',
          '1.5e-3',
        ]);
        expect(output.contains('1024 shots'), output);
      });
    });
  });
}

Future<String> _runExample(String name, List<String> arguments) async {
  final result = await Process.run(
    Platform.resolvedExecutable,
    ['run', 'example/$name.dart', ...arguments],
    stdoutEncoding: utf8,
    stderrEncoding: utf8,
  );
  expect(result.exitCode == 0, '${result.stdout}${result.stderr}');
  return result.stdout as String;
}
