// This code is part of alqontrol.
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

import 'package:alqontrol/alqontrol.dart';

import 'utils/checks.dart';
import 'utils/circuits.dart';
import 'utils/stand_in.dart';

const token = 'app-token';

/// The private key of `lab`, a client that the stand-in knows.
const clientKey = '../../crates/remote/stand-in/client_key.pem';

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
      [3, true, '2026.12.0', 'Three qubits in a row'],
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
    await getThrown<RangeError>(() => result.getCounts(2));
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
    await getThrown<AlqontrolException>(() => backendItself.forUser('bob').job(job.jobId));
  });

  await test('A key that cannot be read is refused', () async {
    final refused = await getThrown<AlqontrolException>(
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
  final error = await getThrown<AlqontrolException>(call);
  expectSame(error.kind, kind);
  expect(error.message.contains(message), error.message);
}
