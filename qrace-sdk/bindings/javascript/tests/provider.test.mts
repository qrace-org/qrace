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

import assert from 'node:assert/strict';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';

import {
  QraceError,
  isFinalStatus,
  JobData,
  Provider,
  QuantumCircuit,
  simulate,
  transpile,
  type Complex,
  type ErrorKind,
} from 'qrace';

import { newBellPair } from './utils/circuits.mts';
import { CLIENT_KEY, startStandIn, type StandIn } from './utils/stand-in.mts';

const TOKEN = 'app-token';

let standIn: StandIn;
let provider: Provider;
let folder: string;

before(async () => {
  folder = await mkdtemp(join(tmpdir(), 'qrace-provider-'));
  standIn = await startStandIn();
  provider = new Provider(standIn.url, TOKEN);
});

after(async () => {
  await rm(folder, { recursive: true });
  await standIn.stop();
});

test('the backends of a server are listed', async () => {
  const [simulator, offline, ...others] = await provider.backends();

  assert.equal(others.length, 0);
  assert.deepEqual([simulator!.name, offline!.name], ['sim_3q', 'offline']);
  assert.deepEqual([simulator!.isOnline, offline!.isOnline], [true, false]);
  assert.equal(simulator!.numQubits, 3);
  assert.equal(simulator!.isSimulator, true);
  assert.equal(simulator!.version, '2027.1.0-rc.2');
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
  assert.throws(() => result.getCounts(2), isRefusal('invalid input', /there is no circuit 2/));
});

test('the bits of each shot come in order', async () => {
  const backend = await provider.getBackend('sim_3q');

  const result = await (await backend.run(newBellPair(), { shots: 3 })).result();

  assert.equal(result.measLevel, 2);
  assert.deepEqual(result.getMemory(), ['00', '11', '00']);
  assert.throws(() => result.getPoints(), isRefusal('invalid input', /levels 0 and 1 only/));
});

test('the points of each measured bit are read', async () => {
  const backend = await provider.getBackend('sim_3q');
  const options = { shots: 2, measLevel: 1 } as const;

  const single = await (await backend.run(newBellPair(), options)).result();
  const averaged = await backend.run(newBellPair(), { ...options, measReturn: 'avg' });
  const average = await averaged.result();

  assert.equal(single.measLevel, 1);
  assert.deepEqual(single.getPoints(), [
    [{ re: -1, im: 0.5 }, { re: 1, im: 0.5 }],
    [{ re: -1, im: 1.5 }, { re: 1, im: 1.5 }],
  ]);
  assert.deepEqual(average.getPoints(), [[{ re: 0, im: 0.5 }], [{ re: 0, im: 1.5 }]]);
  assert.throws(() => single.getCounts(), isRefusal('invalid input', /level 2 only/));
});

test('the signal is read', async () => {
  const backend = await provider.getBackend('sim_3q');

  const result = await (await backend.run(newBellPair(), { shots: 2, measLevel: 0 })).result();

  assert.equal(result.measLevel, 0);
  assert.deepEqual(result.getPoints(), [newSignal(0), newSignal(1)]);
});

test('the data of a job are saved and read', async () => {
  const backend = await provider.getBackend('sim_3q');
  const job = await backend.run(newBellPair(), { shots: 2, measLevel: 0 });
  const path = join(folder, 'job.npz');

  await job.saveData(path);
  const data = await JobData.read(path);

  assert.deepEqual([data.jobId, data.shots], [job.jobId, 2]);
  assert.deepEqual([data.measLevel, data.measReturn], [0, 'avg']);
  const second = data.measurements[1]!;
  assert.deepEqual([second.circuit, second.qubit, second.clbit], [0, 7, 1]);
  assert.deepEqual([second.frequency, second.start], [50e6, 2e-6]);
  assert.deepEqual(second.points(), newSignal(1));
  assert.deepEqual(data.measurements, (await job.data()).measurements);
});

test('the points behind the bits are in the data', async () => {
  const backend = await provider.getBackend('sim_3q');

  const data = await (await backend.run(newBellPair(), { shots: 2 })).data();

  assert.equal(data.measLevel, 2);
  const first = data.measurements[0]!;
  assert.deepEqual(first.points(), [{ re: -1, im: 0.5 }, { re: 1, im: 0.5 }]);
  assert.equal(first.frequency, undefined);
  data.close();
  assert.throws(() => first.points(), isRefusal('invalid input', /closed/));
});

test('a level or a file that there is not is refused', async () => {
  const backend = await provider.getBackend('sim_3q');
  const run = (options: object) => backend.run(newBellPair(), options);

  await assert.rejects(run({ measLevel: 3 }), isRefusal('invalid input', /measLevel .* not 3/));
  await assert.rejects(run({ measReturn: 'all' }), isRefusal('invalid input', /not "all"/));
  const single = run({ measLevel: 0, measReturn: 'single' });
  await assert.rejects(single, isRefusal('invalid input', /mean/));
  await assert.rejects(JobData.read(join(folder, 'nowhere.npz')), /nowhere\.npz/);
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

/** The signal that the stand-in gives of a measured bit. */
function newSignal(bit: number): Complex[] {
  return [0, 1, 2, 3].map((re) => ({ re, im: bit + 0.5 }));
}

function isRefusal(kind: ErrorKind, message: RegExp): (error: unknown) => boolean {
  return (error) =>
    error instanceof QraceError && error.kind === kind && message.test(error.message);
}

test('a client with a key sends jobs for its users', async () => {
  const backendItself = Provider.withKey(standIn.url, 'lab', CLIENT_KEY);
  const ofAda = backendItself.forUser('ada');

  const job = await (await ofAda.getBackend('sim_3q')).run(newBellPair(), { shots: 10 });

  const found = await ofAda.job(job.jobId);
  assert.deepEqual((await found.result()).getCounts(), newCounts(5));
  await assert.rejects(backendItself.forUser('bob').job(job.jobId), QraceError);
});

test('a key that cannot be read is refused', () => {
  assert.throws(() => Provider.withKey(standIn.url, 'lab', 'missing.key'), /missing\.key/);
});
