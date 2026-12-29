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

/// What the generated layer does that the package does not show.
library;

import 'dart:io';

import 'package:qrace_control/src/generated/qrace_control/api.dart' as layer;
import 'package:qrace_control/src/generated/qrace_twin/api.dart' as twin_layer;

import 'utils/checks.dart';
import 'utils/two_qubits.dart';

Future<void> main() async {
  await test('The library that is loaded says the version of its source', () async {
    expect(layer.getVersion() == layer.version, layer.getVersion());
    expect(twin_layer.getVersion() == twin_layer.version, twin_layer.getVersion());
  });

  await test('A handle that is closed is refused, and may be closed again', () async {
    final options = layer.conversionOptionsNew();
    await options.close();
    await options.close();

    await getThrown<StateError>(() => layer.conversionOptionsSetTimeStep(options, 1e-9));
  });

  await test('A handle that a longer call uses is not changed under it, nor freed', () async {
    final options = layer.conversionOptionsNew();

    final first = layer.convertToSchedule(one, options);
    final second = layer.convertToSchedule(one, options);
    await getThrown<StateError>(() => layer.conversionOptionsSetTimeStep(options, 1e-9));
    final closed = options.close();

    await getThrown<StateError>(() => layer.convertToSchedule(one, options));
    await Future.wait([first, second]);
    await closed;
  });

  await test('Longer calls on one handle are done one after the other', () async {
    final options = layer.conversionOptionsNew();
    final long = 'include "stdgates.inc"; qubit q; ${'x q; ' * 20000}';
    final done = <String>[];

    await Future.wait([
      layer.convertToSchedule(long, options).then((_) => done.add('long')),
      layer.convertToSchedule(one, options).then((_) => done.add('short')),
      layer.convertToSchedule(one, null).then((_) => done.add('on no handle')),
      options.close().then((_) => done.add('closed')),
      options.close().then((_) => done.add('closed again')),
    ]);

    expect(done.join(', ') == 'on no handle, long, short, closed, closed again', done);
  });

  await test('Results are given back to the library, without the arrays they do not have', () async {
    const result = layer.AcquisitionResult(
      label: 'c',
      protocol: layer.AcquisitionProtocol.thresholdedIqIntegration,
      binMode: layer.BinMode.append,
      repetitions: 2,
      kind: layer.ValuesKind.thresholded,
      values: [0, 1],
    );
    const program = 'output bit c; qubit q; c = measure q;';

    final outputs = await layer.computeOutputs(program, null, [result], 2);

    final output = layer.outputsGet(outputs, 0);
    expect(output.name == 'c' && output.bools.join(' ') == 'false true', output.bools);
  });

  await test('Lists that share a length must be as long as each other', () async {
    const result = layer.AcquisitionResult(values: [0, 1], imaginary: [1, 2, 3]);

    final error = await getThrown<ArgumentError>(() => layer.computeOutputs(one, null, [result], 2));

    expect('$error'.contains('differ in length'), error);
  });

  await test('Memory does not grow with what is made and let go of', () async {
    await _makeMany();
    final before = ProcessInfo.currentRss;

    await _makeMany();

    final growth = ProcessInfo.currentRss - before;
    expect(growth < 30e6, growth);
  });
}

/// Reads a device over and over, some 5 MB of it in the library each time it is not freed.
Future<void> _makeMany() async {
  final text = device.toJson();
  for (var index = 0; index < 3000; index++) {
    layer.deviceConfigRead(text, layer.Format.json);
    if (index % 100 == 0) {
      // Dart runs its finalizers between two events.
      await Future<void>.delayed(Duration.zero);
    }
  }
}
