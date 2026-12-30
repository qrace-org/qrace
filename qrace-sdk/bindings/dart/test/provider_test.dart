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

import 'package:qrace/qrace.dart';

import 'utils/checks.dart';
import 'utils/circuits.dart';
import 'utils/stand_in.dart';

const token = 'app-token';

/// The private key of `lab`, a client that the stand-in knows.
const clientKey = '../../crates/remote/stand-in/client_key.pem';

const pointsOfTwoShots = [
  [Complex(-1, 0.5), Complex(1, 0.5)],
  [Complex(-1, 1.5), Complex(1, 1.5)],
];
const signals = [
  [Complex(0, 0.5), Complex(1, 0.5), Complex(2, 0.5), Complex(3, 0.5)],
  [Complex(0, 1.5), Complex(1, 1.5), Complex(2, 1.5), Complex(3, 1.5)],
];

Future<void> main() async {
  final standIn = await StandIn.start();
  try {
    await runTests(standIn.url);
  } finally {
    await standIn.stop();
  }
}

Future<void> runTests(String url) async {
  final provider = Provider(url, token: token);
  final backend = await provider.getBackend('sim_3q');

  await test('The backends of a server are listed', () async {
    final backends = await provider.backends();

    expectSame([for (final each in backends) each.name], ['sim_3q', 'offline']);
    expectSame([for (final each in backends) each.isOnline], [true, false]);
    expectSame(
      [backend.numQubits, backend.isSimulator, backend.version, backend.description],
      [3, true, '2027.1.0-rc.2', 'Three qubits in a row'],
    );
  });

  await test('A circuit is fitted to a backend, run and counted', () async {
    final fitted = await transpile(makeBellPair(), await backend.target());

    final job = await backend.run(fitted.circuit, shots: 100);

    expectSame(await job.wait(), JobStatus.done);
    final result = await job.result();
    expectSame(result.shots, 100);
    expectSame(result.getCounts(), {'00': 50, '11': 50});
  });

  await test('Several circuits are one job', () async {
    final job = await backend.runAll([makeBellPair(), makeBellPair()..measureAll()]);

    final result = await job.result();

    expectSame(result.shots, 1024);
    expectSame(result.getCounts(1), {'00 00': 512, '11 11': 512});
    await expectRefused(() async => result.getCounts(2), ErrorKind.invalidInput, 'there is no circuit 2');
    await getThrown<RangeError>(() => result.getCounts(-1));
  });

  await test('The bits of each shot come in order', () async {
    final result = await (await backend.run(makeBellPair(), shots: 3)).result();

    expectSame(result.measLevel, MeasLevel.classified);
    expectSame(result.getMemory(), ['00', '11', '00']);
    await expectRefused(() async => result.getPoints(), ErrorKind.invalidInput, 'levels 0 and 1 only');
  });

  await test('The points of each measured bit are read', () async {
    Future<JobResult> measure({MeasReturnType? measReturn}) async {
      final job = await backend.run(
        makeBellPair(),
        shots: 2,
        measLevel: MeasLevel.kerneled,
        measReturn: measReturn,
      );
      return job.result();
    }

    final single = await measure();
    final average = await measure(measReturn: MeasReturnType.average);

    expectSame(single.measLevel, MeasLevel.kerneled);
    expectSame(single.getPoints(), pointsOfTwoShots);
    expectSame(average.getPoints(), [
      [const Complex(0, 0.5)],
      [const Complex(0, 1.5)],
    ]);
    await expectRefused(() async => single.getCounts(), ErrorKind.invalidInput, 'level 2 only');
  });

  await test('The signal is read', () async {
    final job = await backend.run(makeBellPair(), shots: 2, measLevel: MeasLevel.raw);

    final result = await job.result();

    expectSame(result.measLevel, MeasLevel.raw);
    expectSame(result.getPoints(), signals);
  });

  await test('The data of a job are saved and read', () async {
    final folder = await Directory.systemTemp.createTemp('qrace');
    try {
      final job = await backend.run(makeBellPair(), shots: 2, measLevel: MeasLevel.raw);

      await job.saveData('${folder.path}/job.npz');

      for (final data in [await JobData.read('${folder.path}/job.npz'), await job.data()]) {
        expectSame([data.jobId, data.shots], [job.jobId, 2]);
        expectSame([data.measLevel, data.measReturn], [MeasLevel.raw, MeasReturnType.average]);
        expectSame(data.measurements.length, 2);
        final second = data.measurements[1];
        expectSame([second.circuit, second.qubit, second.clbit], [0, 7, 1]);
        expectSame([second.frequency, second.start], [50e6, 2e-6]);
        expectSame(second.points(), signals[1]);
      }
    } finally {
      await folder.delete(recursive: true);
    }
  });

  await test('The points behind the bits are in the data', () async {
    final data = await (await backend.run(makeBellPair(), shots: 2)).data();

    expectSame(data.measLevel, MeasLevel.classified);
    final first = data.measurements[0];
    expectSame(first.points(), pointsOfTwoShots[0]);
    expectSame([first.frequency, first.start], [null, null]);
  });

  await test('A level or a file that there is not is refused', () async {
    await expectRefused(
      () => backend.run(makeBellPair(), measLevel: MeasLevel.raw, measReturn: MeasReturnType.single),
      ErrorKind.invalidInput,
      'mean',
    );
    final refused = await getThrown<QraceException>(() => JobData.read('nowhere.npz'));
    expect(refused.message.contains('nowhere.npz'), refused.message);
  });

  await test('A result and data that are closed are refused', () async {
    final job = await backend.run(makeBellPair(), shots: 2);
    final result = await job.result();
    final data = await job.data();
    final first = data.measurements[0];

    await result.close();
    await data.close();

    await getThrown<StateError>(() => result.getCounts());
    await getThrown<StateError>(first.points);
  });

  await test('A job is found by its id', () async {
    final sent = await backend.run(makeBellPair(), shots: 10);

    final found = await provider.job(sent.jobId);

    expectSame((await found.result()).getCounts(), {'00': 5, '11': 5});
  });

  await test('A client with a key sends jobs for its users', () async {
    final backendItself = Provider.withKey(url, client: 'lab', keyFile: clientKey);
    final ofAda = backendItself.forUser('ada');

    final job = await (await ofAda.getBackend('sim_3q')).run(makeBellPair(), shots: 10);

    final found = await ofAda.job(job.jobId);
    expectSame((await found.result()).getCounts(), {'00': 5, '11': 5});
    await getThrown<QraceException>(() => backendItself.forUser('bob').job(job.jobId));
  });

  await test('A key that cannot be read is refused', () async {
    final refused = await getThrown<QraceException>(
      () => Provider.withKey(url, client: 'lab', keyFile: 'missing.key'),
    );

    expectSame(refused.kind, ErrorKind.invalidInput);
  });

  await test('A job is cancelled', () async {
    final job = await backend.run(makeBellPair());

    await job.cancel();

    expectSame(await job.status(), JobStatus.cancelled);
    expect(JobStatus.cancelled.isFinal);
    await expectRefused(job.result, ErrorKind.backendError, 'was cancelled');
  });

  await test('A job that does not end is waited for no longer than asked', () async {
    final job = await provider.job('queued-job');

    expectSame(await job.wait(timeout: const Duration(milliseconds: 10)), JobStatus.queued);
    expectSame(await job.wait(timeout: Duration.zero), JobStatus.queued);
  });

  await test('Many jobs are waited for at once while other calls go on', () async {
    final job = await provider.job('queued-job');
    var isWaiting = true;
    final waits = Future.wait([
      for (var index = 0; index < 64; index++) job.wait(timeout: const Duration(seconds: 3)),
    ]).whenComplete(() => isWaiting = false);

    final counts = (await simulate(makeBellPair())).getCounts();

    expect(isWaiting, 'the simulation waited for the jobs');
    expectSame(counts.keys.toList(), ['00', '11']);
    expectSame((await waits).toSet(), {JobStatus.queued});
  });

  await test('A timeout below zero is refused', () async {
    final job = await provider.job('queued-job');

    await getThrown<ArgumentError>(() => job.wait(timeout: const Duration(seconds: -1)));
  });

  await test('What goes wrong has a kind of its own', () async {
    final failed = await provider.job('failed-job');

    await expectRefused(failed.result, ErrorKind.backendError, 'qubit 0 is not calibrated');
    await expectRefused(
      () => backend.run(makeBellPair(), shots: 1000001),
      ErrorKind.invalidInput,
      'at most 1000000 shots',
    );
    await expectRefused(
      Provider(url, token: 'another').backends,
      ErrorKind.invalidInput,
      'token is not valid',
    );
    // Nothing listens on port 1.
    await expectRefused(Provider('http://127.0.0.1:1').backends, ErrorKind.connectionError, '');
    await getThrown<RangeError>(() => backend.run(makeBellPair(), shots: -1));
  });

  await test('A provider that is closed is refused', () async {
    await provider.close();

    await getThrown<StateError>(provider.backends);
  });
}

/// Stops the test unless a call is refused for a reason of a kind.
Future<void> expectRefused(Future<Object?> Function() call, ErrorKind kind, String message) async {
  final error = await getThrown<QraceException>(call);
  expectSame(error.kind, kind);
  expect(error.message.contains(message), error.message);
}
