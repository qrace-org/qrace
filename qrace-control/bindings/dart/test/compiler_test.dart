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

import 'dart:async';
import 'dart:io';

import 'package:qrace_control/qrace_control.dart';

import 'utils/checks.dart';
import 'utils/two_qubits.dart';

Future<void> main() async {
  await test('A program is compiled for each cluster it runs on', () async {
    final compiled = await compile(one, device: device, hardware: hardware);

    expect(compiled.clusters.keys.join() == 'cluster');
    expect(compiled.generic.isEmpty);
  });

  await test('A document is read the same from a file and from a text', () async {
    expect(DeviceConfig.fromJson(device.toJson()).toJson() == device.toJson());
    expect(HardwareConfig.fromYaml(hardware.toJson()).toJson() == hardware.toJson());
    await getThrown<ArgumentError>(() => DeviceConfig.fromFile('device.txt'));
    await getThrown<FileSystemException>(() => DeviceConfig.fromFile('missing.json'));
  });

  await test('A file with a zero byte is refused, and not read up to it', () async {
    final chip = Chip.fromFile(getPath('chip.toml'));

    await _withFile('${chip.toJson()}\u0000garbage', 'chip.json', (path) async {
      await getThrown<ArgumentError>(() => Chip.fromFile(path));
    });
  });

  await test('A file with a byte order mark is read without it', () async {
    await _withFile('\uFEFF${device.toJson()}', 'device.JSON', (path) {
      expect(DeviceConfig.fromFile(path).toJson() == device.toJson());
    });
  });

  await test('Instructions are read back from the JSON they are written as', () async {
    final json = (await compileTwoQubits(one)).toJson();

    expect(ClusterInstructions.fromJson(json).toJson() == json);
  });

  await test('An input is a number, a truth value or a list', () async {
    final expected = await _compileWithInput('int value', 'value * 100ns', 3);
    final table = [
      [7.0, 1],
      [2, 7.0],
    ];

    final same = [
      await _compileWithInput('float value', 'value * 100ns', 3),
      await _compileWithInput('float value', 'value * 200ns', 1.5),
      await _compileWithInput('duration value', 'value', 3e-7),
      await _compileWithInput('bool value', '(1 + 2 * int(value)) * 100ns', true),
      await _compileWithInput('array[int, 2] value', '(value[0] + value[1]) * 100ns', [1, 2]),
      await _compileWithInput('array[float, 2, 2] value', '(value[0, 1] + value[1, 0]) * 100ns', table),
    ];

    expect(same.every((instructions) => instructions == expected));
  });

  await test('A list that is no input is refused', () async {
    for (final value in <Object>[
      [
        [1, 2],
        [3],
      ],
      [1, true],
      'text',
    ]) {
      await getThrown<ArgumentError>(() => _compileWithInput('array[int, 2] value', 'value[0] * 1ns', value));
    }
  });

  await test('An included file is given as its text', () async {
    final included = await compile(
      'include "mine.inc"; qubit q; flip q; bit c = measure q;',
      device: device,
      hardware: hardware,
      includes: {'mine.inc': 'include "stdgates.inc"; gate flip a { x a; }'},
    );

    final written = await compileTwoQubits('include "stdgates.inc"; qubit q; x q; bit c = measure q;');
    expect(included.clusters['cluster']!.toJson() == written.toJson());
  });

  await test('dt is as long as it is told to be', () async {
    final inSteps = await compile(
      'qubit q; delay[100dt] q; bit c = measure q;',
      device: device,
      hardware: hardware,
      timeStep: 4e-9,
    );

    final inTime = await compileTwoQubits('qubit q; delay[400ns] q; bit c = measure q;');
    expect(inSteps.clusters['cluster']!.toJson() == inTime.toJson());
  });

  await test('A mistake in a program is an error with where it is', () async {
    final error = await getThrown<ControlException>(() => compileTwoQubits('qubit q;\n\n  ¤'));

    expect(error.kind == ErrorKind.invalidInput);
    expect(error.line == 3 && error.column == 3, '${error.line}:${error.column}');
  });

  await test('What cannot be used is refused', () async {
    final error = await getThrown<ControlException>(
      () => compile(one, device: device, hardware: hardware, maxOperations: 1),
    );
    expect(error.kind == ErrorKind.unsupported);

    await getThrown<RangeError>(() => compile(one, device: device, hardware: hardware, maxOperations: -1));
    await getThrown<RangeError>(() => compileTwoQubits(one, repetitions: -1));
    await getThrown<RangeError>(() => compileTwoQubits(one, repetitions: 0x100000000));
    await getThrown<ArgumentError>(() => compileTwoQubits('qubit q;\u0000'));
  });

  await test('A configuration may be read while a program compiles for it', () async {
    final compiling = compileTwoQubits(one);

    expect(device.toJson().isNotEmpty && hardware.toJson().isNotEmpty);
    await compiling;
  });

  await test('Several programs compile at one time, and hold up nothing else', () async {
    var isCompiled = false;
    final compiling = Future.wait([
      for (var index = 0; index < 8; index++) compileTwoQubits(one),
    ]).whenComplete(() => isCompiled = true);

    await Future<void>.delayed(Duration.zero);
    expect(!isCompiled);

    final compiled = await compiling;
    expect({for (final instructions in compiled) instructions.toJson()}.length == 1);
  });
}

/// Compiles a program that declares one input and waits for as long as it says.
Future<String> _compileWithInput(String declaration, String delay, Object value) async {
  final program = 'input $declaration; qubit q; delay[$delay] q; bit c = measure q;';
  return (await compileTwoQubits(program, inputs: {'value': value})).toJson();
}

/// Writes a file for a test, and removes it once the test is done with it.
Future<void> _withFile(String text, String name, FutureOr<void> Function(String path) use) async {
  final folder = Directory.systemTemp.createTempSync();
  try {
    final file = File('${folder.path}/$name')..writeAsStringSync(text);
    await use(file.path);
  } finally {
    folder.deleteSync(recursive: true);
  }
}
