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

import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';

import {
  AlqontrolError,
  isFinalStatus,
  Provider,
  QuantumCircuit,
  simulate,
  transpile,
  type ErrorKind,
} from '@placeholder/alqontrol';

import { newBellPair } from './utils/circuits.mts';
import { CLIENT_KEY, startStandIn, type StandIn } from './utils/stand-in.mts';

const TOKEN = 'app-token';

let standIn: StandIn;
let provider: Provider;

before(async () => {
  standIn = await startStandIn();
  provider = new Provider(standIn.url, TOKEN);
});

after(() => standIn.stop());

test('the backends of a server are listed', async () => {
  const [simulator, offline, ...others] = await provider.backends();

  assert.equal(others.length, 0);
  assert.deepEqual([simulator!.name, offline!.name], ['sim_3q', 'offline']);
  assert.deepEqual([simulator!.isOnline, offline!.isOnline], [true, false]);
  assert.equal(simulator!.numQubits, 3);
  assert.equal(simulator!.isSimulator, true);
  assert.equal(simulator!.version, '2026.12.0');
  assert.equal(simulator!.description, 'Three qubits in a row');
});

test('a circuit is fitted to a backend, run and counted', async () => {
  const backend = await provider.getBackend('sim_3q');
  const fitted = await transpile(newBellPair(), await backend.target());

  const job = await backend.run(fitted.circuit, { shots: 100 });

  assert.equal(await job.wait(), 'done');
  const result = await job.result();
  assert.equal(result.shots, 100);
  assert.deepEqual(result.getCounts(), newCounts(50));
});

test('several circuits are one job', async () => {
  const measuredTwice = QuantumCircuit.fromQasm(
    'include "stdgates.inc"; qubit[2] q; bit[2] a; bit[2] b;' +
      ' h q[0]; cx q[0], q[1]; a = measure q; b = measure q;',
  );
  const backend = await provider.getBackend('sim_3q');

  const job = await backend.run([newBellPair(), measuredTwice]);
  const result = await job.result();

  assert.equal(result.shots, 1024);
  assert.deepEqual(result.getCounts(1), new Map([['00 00', 512], ['11 11', 512]]));
  assert.throws(() => result.getCounts(2), isRefusal('invalid input', /below 2/));
});

test('a circuit is sent as it is when the job is made', async () => {
  const backend = await provider.getBackend('sim_3q');
  const circuit = newBellPair();

  const sending = backend.run(circuit, { shots: 10 });
  circuit.close();

  assert.deepEqual((await (await sending).result()).getCounts(), newCounts(5));
});

test('a job is found by its id', async () => {
  const backend = await provider.getBackend('sim_3q');
  const sent = await backend.run(newBellPair(), { shots: 10 });

  const found = await provider.job(sent.jobId);

  assert.deepEqual((await found.result()).getCounts(), newCounts(5));
});

test('a job is cancelled', async () => {
  const backend = await provider.getBackend('sim_3q');
  const job = await backend.run(newBellPair());

  await job.cancel();

  assert.equal(await job.status(), 'cancelled');
  assert.equal(isFinalStatus('cancelled'), true);
  await assert.rejects(job.result(), isRefusal('backend error', /was cancelled/));
});

test('a job that does not end is waited for no longer than asked', async () => {
  const job = await provider.job('queued-job');

  assert.equal(await job.wait({ timeout: 0.01 }), 'queued');
  assert.equal(await job.wait({ timeout: 0 }), 'queued');
});

test('waiting for a job is aborted', async () => {
  const job = await provider.job('queued-job');
  const start = performance.now();

  await assert.rejects(job.result({ signal: AbortSignal.timeout(200) }), { name: 'TimeoutError' });
  await assert.rejects(job.wait({ signal: AbortSignal.abort() }), { name: 'AbortError' });

  assert.ok(performance.now() - start < 10_000);
});

test('other calls go on while many jobs are waited for', async () => {
  const job = await provider.job('queued-job');
  const stop = new AbortController();
  const waits = Array.from({ length: 64 }, () => job.wait({ signal: stop.signal }));
  const outcomes = Promise.allSettled(waits);
  await sleep(300);

  const counted = await simulate(newBellPair(), { shots: 10 });
  stop.abort();

  assert.equal(counted.shots, 10);
  for (const outcome of await outcomes) {
    assert.equal(outcome.status, 'rejected');
  }
});

test('a timeout that is no time is refused', async () => {
  const job = await provider.job('queued-job');

  for (const timeout of [-1, Number.NaN]) {
    await assert.rejects(job.wait({ timeout }), isRefusal('invalid input', /timeout/));
  }
});

test('a provider that is closed is not asked', async () => {
  const closed = new Provider(standIn.url, TOKEN);

  closed.close();

  await assert.rejects(closed.backends(), isRefusal('invalid input', /closed/));
});

test('what goes wrong has a kind of its own', async () => {
  const failed = await provider.job('failed-job');
  const backend = await provider.getBackend('sim_3q');

  await assert.rejects(failed.result(), isRefusal('backend error', /qubit 0 is not calibrated/));
  const tooMany = isRefusal('invalid input', /at most 1000000 shots/);
  await assert.rejects(backend.run(newBellPair(), { shots: 1_000_001 }), tooMany);
  const unknown = new Provider(standIn.url, 'another').backends();
  await assert.rejects(unknown, isRefusal('invalid input', /the token is not valid/));
  // Nothing listens on port 1.
  const unreachable = new Provider('http://127.0.0.1:1').backends();
  await assert.rejects(unreachable, isRefusal('connection error', /./));
});

/** The counts of a Bell pair on the stand-in, which gives each of its outcomes this many. */
function newCounts(count: number): Map<string, number> {
  return new Map([
    ['00', count],
    ['11', count],
  ]);
}

function isRefusal(kind: ErrorKind, message: RegExp): (error: unknown) => boolean {
  return (error) =>
    error instanceof AlqontrolError && error.kind === kind && message.test(error.message);
}

test('a client with a key sends jobs for its users', async () => {
  const backendItself = Provider.withKey(standIn.url, 'lab', CLIENT_KEY);
  const ofAda = backendItself.forUser('ada');

  const job = await (await ofAda.getBackend('sim_3q')).run(newBellPair(), { shots: 10 });

  const found = await ofAda.job(job.jobId);
  assert.deepEqual((await found.result()).getCounts(), newCounts(5));
  await assert.rejects(backendItself.forUser('bob').job(job.jobId), AlqontrolError);
});

test('a key that cannot be read is refused', () => {
  assert.throws(() => Provider.withKey(standIn.url, 'lab', 'missing.key'), /missing\.key/);
});
