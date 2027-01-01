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

/// A pulse that is read as a point of the IQ plane.
const readPoint = '''
  OPENQASM 3;
  defcalgrammar "openpulse";
  bit point;
  cal {
    port q0_res;
    frame q0_ro = newframe(q0_res, 6.4995e9, 0.0);
    @qrace.clock q0.ro
    frame q0_acquire = newframe(q0_res, 6.4995e9, 0.0);
    play(q0_ro, constant(0.05, 1200ns));
    delay[100ns] q0_acquire;
    point = capture_v1(q0_acquire, 1us);
  }
''';

Future<void> main() async {
  await test('A cluster says what it is and has', () async {
    final twin = await startTwoQubits();
    final cluster = await Cluster.connect(twin.clusterAddress);

    final modules = await cluster.getModules();

    expect((await cluster.getIdentity()).manufacturer == 'Qblox');
    expect(modules.keys.join(' ') == '2 4 6', modules);
    expect(modules[4] == (model: 'cluster_qrm', isRf: true));
    await cluster.close();
    await twin.stop();
  });

  await test('A program runs from its start to its bits', () async {
    final results = await runOnTwin(one, 50);

    final result = results['c']!;
    expect(results.length == 1);
    expect(result.protocol == AcquisitionProtocol.thresholdedIqIntegration);
    expect(result.binMode == BinMode.append);
    expect(result.repetitions == 50);
    final bits = _getBits(result);
    expect(bits.length == 50 && bits.every((bit) => bit == 1), bits);
  });

  await test('A run is stopped while it is waited for', () async {
    final instructions = await compileTwoQubits(one);
    final twin = await startTwoQubits();
    final cluster = await Cluster.connect(twin.clusterAddress);
    await cluster.prepare(instructions);
    await cluster.arm(instructions);
    // It runs until the sequencer that it synchronizes with, which is not started.
    await cluster.startSequencer(2, 0);
    final waiting = getThrown<ControlException>(() => cluster.waitUntilDone(instructions));
    await Future<void>.delayed(const Duration(milliseconds: 50));

    cluster.stopRun();

    expect((await waiting).kind == ErrorKind.stopped);
    expect((await cluster.run(instructions)).keys.single == 'c');
    await cluster.close();
    await twin.stop();
  });

  await test('Two entangled qubits measure the same nearly always', () async {
    final results = await runOnTwin(File(getPath('bell.qasm')).readAsStringSync(), 200);

    final first = _getBits(results['c[0]']!);
    final second = _getBits(results['c[1]']!);
    final oneCount = first.where((bit) => bit == 1).length;
    final sameCount = first.indexed.where((item) => item.$2 == second[item.$1]).length;
    expect(oneCount >= 60 && oneCount <= 140, oneCount);
    expect(sameCount >= 170, sameCount);
  });

  await test('Points of the IQ plane are the same on twins of one seed', () async {
    final first = _getPoints((await runOnTwin(readPoint, 4))['point']!);
    final second = _getPoints((await runOnTwin(readPoint, 4))['point']!);

    expect(first.length == 4 && first.every((point) => point.i != 0 && point.q != 0), first);
    expect(first.toString() == second.toString());
  });

  await test('Runs asked for at one time each get the results of their own program', () async {
    final instructions = [
      await compileTwoQubits(one.replaceFirst('x q;', ''), repetitions: 20),
      await compileTwoQubits(one, repetitions: 20),
    ];
    final twin = await startTwoQubits(seed: 7);
    final cluster = await Cluster.connect(twin.clusterAddress);

    final runs = await Future.wait([
      for (var index = 0; index < 6; index++) cluster.run(instructions[index % 2]),
    ]);

    for (final (index, results) in runs.indexed) {
      final sum = _getBits(results['c']!).reduce((a, b) => a + b);
      // Now and then a qubit decays while it is read.
      expect((sum > 10) == (index % 2 == 1), 'run $index has $sum');
    }
    await cluster.close();
    await twin.stop();
  });

  await test('Two clusters run the same instructions at one time', () async {
    final instructions = await compileTwoQubits(one, repetitions: 20);

    final runs = await Future.wait([
      for (var index = 0; index < 2; index++)
        () async {
          final twin = await startTwoQubits(seed: 7);
          final cluster = await Cluster.connect(twin.clusterAddress);
          final results = await cluster.run(instructions);
          await cluster.close();
          await twin.stop();
          return _getBits(results['c']!);
        }(),
    ]);

    expect(runs[0].join() == runs[1].join());
  });

  await test('A slot has the module it is told to', () async {
    final twin = await startTwoQubits(modules: {8: ModuleType.qtm});
    final cluster = await Cluster.connect(twin.clusterAddress);

    expect((await cluster.getModules())[8]?.model == 'cluster_qtm');
    await cluster.close();
    await twin.stop();
    await getThrown<RangeError>(() => startTwoQubits(modules: {-1: ModuleType.qtm}));
  });

  await test('A chip and its wiring are read and written', () async {
    expect(Chip.fromFile(getPath('chip.toml')).toJson().contains('"transmons"'));
    expect(Wiring.fromFile(getPath('wiring.toml')).toJson().contains('"drives"'));
    final error = await getThrown<ControlException>(() => Chip.fromToml('transmons = 3'));
    expect(error.kind == ErrorKind.invalidInput);
  });

  await test('A cluster that is closed or not there is refused', () async {
    final twin = await startTwoQubits();
    final cluster = await Cluster.connect(twin.clusterAddress);
    await cluster.close();
    await cluster.close();
    await getThrown<StateError>(cluster.getIdentity);

    await twin.stop();
    await twin.stop();
    final error = await getThrown<ControlException>(
      () => Cluster.connect(twin.clusterAddress, timeout: const Duration(seconds: 1)),
    );
    expect(error.kind == ErrorKind.connection);
  });

  await test('A failure that nothing waits for is not lost', () async {
    final instructions = await compileTwoQubits(one);
    final twin = await startTwoQubits();
    final cluster = await Cluster.connect(twin.clusterAddress);
    final failure = Completer<Object>();

    runZonedGuarded(() => unawaited(cluster.getResults(instructions)), (error, _) => failure.complete(error));

    expect(await failure.future is ControlException);
    expect((await cluster.getIdentity()).manufacturer == 'Qblox');
    await cluster.close();
    await twin.stop();
  });

  await test('A run with a wrong timeout does not touch the cluster', () async {
    final instructions = await compileTwoQubits(one);
    final twin = await startTwoQubits();
    final cluster = await Cluster.connect(twin.clusterAddress);

    for (final timeout in const [Duration.zero, Duration(seconds: -1), Duration(days: 50)]) {
      await getThrown<ArgumentError>(() => cluster.run(instructions, timeout: timeout));
    }

    final error = await getThrown<ControlException>(() => cluster.getResults(instructions));
    expect(error.message.contains('were the instructions prepared?'), error);
    await cluster.close();
    await twin.stop();
  });
}

List<double> _getBits(AcquisitionResult result) => (result.values as Thresholded).bits;

List<IqPoint> _getPoints(AcquisitionResult result) => (result.values as IqPoints).points;
