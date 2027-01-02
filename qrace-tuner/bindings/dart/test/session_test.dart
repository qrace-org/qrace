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
import 'dart:convert';
import 'dart:io';

import 'package:qrace_tuner/qrace_tuner.dart';

import 'utils/checks.dart';
import 'utils/two_transmons.dart';

const _resonator = 'resonator_spectroscopy';
const _rabiNodes = [_resonator, 'qubit_01_spectroscopy', 'rabi_oscillations'];

/// Sessions on a twin of a chip.
Future<void> main() async {
  await test('a qubit is tuned, and each node is told as it starts and ends', () async {
    await withSession((session) async {
      final told = <String>[];

      final runs = await session.tune(
        'rabi_oscillations',
        onProgress: (progress) {
          expectSame(progress.elements, ['q06']);
          told.add('${progress.run == null ? 'start' : 'end'} ${progress.node}');
        },
      );

      expectSame([for (final run in runs) run.node], _rabiNodes);
      expectSame(told, [
        for (final node in _rabiNodes) ...['start $node', 'end $node'],
      ]);
      expectNear(runs[1].fits['q06']!['frequency']!.value, 4.8e9, 1e6);
      final state = jsonDecode((await session.getDeviceState()).toJson()) as Map;
      expect('$state'.contains('rabi_oscillations: calibrated'), state);
      expect((await session.getDeviceFile()).contains('defcal'));
    });
  });

  await test('what a node measured has an I and a Q for each point of its axes', () async {
    await withSession((session) async {
      final variable = (await session.runNode(_resonator)).dataset.variables['yq06']!;

      expect(variable.real.isNotEmpty);
      expectSame(variable.real.length, variable.shape.reduce((count, length) => count * length));
      expectSame(variable.imaginary!.length, variable.real.length);
      expectSame(variable.axes.length, variable.shape.length);
    });
  });

  await test('what a session records is analysed to the same fits', () async {
    final twin = await startTwin();
    final output = Directory.systemTemp.createTempSync('qrace-tuner-');
    final session = await openSession(twin.clusterAddress, output: output.path);

    final run = await session.runNode(_resonator);

    final files = output.listSync(recursive: true);
    final folder = files.firstWhere((file) => file.path.endsWith('dataset.json')).parent.path;
    expectSame((await readDataset(folder)).variables['yq06']!.real, run.dataset.variables['yq06']!.real);
    expectSame(await analyse(_resonator, folder, 'q06'), run.fits['q06']);
    output.deleteSync(recursive: true);
  });

  await test('a session starts from what an earlier one found', () async {
    final twin = await startTwin();
    final earlier = await openSession(twin.clusterAddress);
    await earlier.tune(_resonator);
    final state = await earlier.getDeviceState();
    await earlier.close();

    final session = await openSession(twin.clusterAddress, start: state);
    final runs = await session.tune('qubit_01_spectroscopy');

    expectSame([for (final run in runs) run.node], ['qubit_01_spectroscopy']);
  });

  await test('nodes run in the order given', () async {
    await withSession((session) async {
      const nodes = [_resonator, 'qubit_01_spectroscopy', _resonator];

      final runs = await session.runNodes(nodes);

      expectSame([for (final run in runs) run.node], nodes);
    });
  });

  await test('a stopped tune throws, and the session goes on', () async {
    await withSession((session) async {
      void stopOnceRun(Progress progress) {
        if (progress.run != null) {
          session.stop();
        }
      }

      final error = await getThrown<TunerException>(
        () => session.tune('rabi_oscillations', onProgress: stopOnceRun),
      );

      expectSame(error.kind, ErrorKind.stopped);
      expect((await session.runNode(_resonator)).fits.containsKey('q06'));
    });
  });

  await test('what the callback throws ends the tune, and the session goes on', () async {
    await withSession((session) async {
      Future<void> fail(Progress progress) async => throw const FormatException('enough');

      final error = await getThrown<FormatException>(
        () => session.tune('rabi_oscillations', onProgress: fail),
      );

      expectSame(error.message, 'enough');
      expect((await session.runNode(_resonator)).fits.containsKey('q06'));
    });
  });

  await test('a stop right after a tune is asked for stops it, and so does a close', () async {
    final ways = <Future<void> Function(Session)>[
      (session) async => session.stop(),
      (session) => session.close(),
      (session) {
        session.stop();
        return session.close();
      },
    ];
    for (final end in ways) {
      await withSession((session) async {
        var startCount = 0;
        final tuning = getThrown<TunerException>(
          () => session.tune(
            'rabi_oscillations',
            onProgress: (progress) => startCount += progress.run == null ? 1 : 0,
          ),
        );

        await end(session);

        expectSame((await tuning).kind, ErrorKind.stopped);
        expect(startCount <= 1);
      });
    }
  });

  await test('another call while a tune runs is refused at once', () async {
    await withSession((session) async {
      final error = await getThrown<TunerException>(
        () => session.tune(
          _resonator,
          onProgress: (_) async {
            await session.runNode(_resonator);
          },
        ),
      );

      expectSame(error.kind, ErrorKind.invalidInput);
      expect(error.message.contains('in a tune'), error);
    });
  });

  await test('the event loop goes on while a node runs', () async {
    await withSession((session) async {
      var tickCount = 0;
      final ticker = Timer.periodic(const Duration(milliseconds: 1), (_) => tickCount++);

      await session.runNode(_resonator);

      ticker.cancel();
      expect(tickCount > 10, tickCount);
    });
  });

  await test('a node that is not known is refused', () async {
    await withSession((session) async {
      final error = await getThrown<TunerException>(() => session.tune('rabi'));

      expectSame(error.kind, ErrorKind.invalidInput);
      expect(error.message.contains('rabi'), error);
    });
  });

  await test('a cluster that is not there is a connection error', () async {
    final error = await getThrown<TunerException>(() => openSession('127.0.0.1:1'));

    expectSame(error.kind, ErrorKind.connection);
  });

  await test('a closed session is refused', () async {
    final twin = await startTwin();
    final session = await openSession(twin.clusterAddress);

    await session.close();
    await session.close();

    await getThrown<StateError>(() => session.runNode(_resonator));
  });

  await test('an SPI configuration without its port, and a wrong timeout, are refused', () async {
    final spiConfig = SpiConfig.fromFile('spi_config.toml');

    await getThrown<ArgumentError>(() => openSession('127.0.0.1:1', spiConfig: spiConfig));
    await getThrown<ArgumentError>(() => openSession('127.0.0.1:1', timeout: Duration.zero));
  });

  await test('a program and a current beyond a limit fail before they are played or set', () async {
    final twin = await startTwin();
    Future<NodeRun> runLimited(String limit, String lower, String node) async {
      final session = await openSession(
        twin.clusterAddress,
        qubits: ['q06', 'q07'],
        couplers: ['q06_q07'],
        spiConfig: SpiConfig.fromFile('spi_config.toml'),
        spiPort: twin.rackAddresses['spi'],
        limits: Limits.fromToml(File('limits.toml').readAsStringSync().replaceFirst(limit, lower)),
      );
      try {
        return await session.runNode(node);
      } finally {
        await session.close();
      }
    }

    final within = await runLimited('readout = 1.0', 'readout = 1.0', _resonator);
    final program = await getThrown<TunerException>(
      () => runLimited('readout = 1.0', 'readout = 0.01', _resonator),
    );
    final current = await getThrown<TunerException>(
      () => runLimited('max_current = 3e-3', 'max_current = 1e-6', 'resonator_spectroscopy_vs_current'),
    );

    expect(within.failures.isEmpty);
    expectSame(program.kind, ErrorKind.invalidInput);
    expect(program.message.contains('max_amplitude'), program);
    expectSame(current.kind, ErrorKind.invalidInput);
    expect(current.message.contains('max_current'), current);
    await twin.stop();
  });

  await test('a CZ is tuned, and the seed file of the backend holds it', () async {
    final twin = await startTwin();
    final session = await openSession(
      twin.clusterAddress,
      qubits: ['q06', 'q07'],
      couplers: ['q06_q07'],
      spiConfig: SpiConfig.fromFile('spi_config.toml'),
      spiPort: twin.rackAddresses['spi'],
    );

    final runs = await session.tune('cz_local_phases');

    expectSame(runs.last.node, 'cz_local_phases');
    final state = await session.getDeviceState();
    expect('${jsonDecode(state.toJson())}'.contains('cz_local_phases: calibrated'));
    expect((await session.getDeviceFile()).contains('defcal cz'));
    final cz = RegExp(r'full_name = "q06_q07"[^\[]*cz_pulse_duration_constant = ');
    expect(cz.hasMatch(state.toCalibrationSeed()));
    await session.close();
    await twin.stop();
  });
}
