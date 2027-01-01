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
import { readFileSync } from 'node:fs';
import { availableParallelism } from 'node:os';
import { test } from 'node:test';

import { Cluster, ControlError } from '@qrace/control';
import { Chip, Twin, type TwinOptions, Wiring } from '@qrace/control/twin';
import { CHIP_PATH, PROGRAM_PATH, WIRING_PATH } from './utils/files.mts';
import { compileForCluster, ONE } from './utils/programs.mts';

const chip = Chip.fromFile(CHIP_PATH);
const wiring = Wiring.fromFile(WIRING_PATH);

/** A pulse that is read as a point of the IQ plane. */
const READ_POINT = `OPENQASM 3;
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
`;

/** Runs a program on a twin of the test chip. */
async function runOnTwin(program: string, repetitions: number, options: TwinOptions = {}) {
  const instructions = await compileForCluster(program, { repetitions });
  using twin = await Twin.start(chip, wiring, options);
  using cluster = await Cluster.connect(twin.clusterAddress);
  return await cluster.run(instructions);
}

test('a cluster says what it is and has', async () => {
  using twin = await Twin.start(chip, wiring);
  using cluster = await Cluster.connect(twin.clusterAddress);

  const identity = await cluster.getIdentity();
  const modules = await cluster.getModules();

  assert.equal(identity.manufacturer, 'Qblox');
  assert.deepEqual([...modules.keys()], [2, 4, 6]);
  assert.deepEqual(modules.get(4), { slot: 4, model: 'cluster_qrm', isRf: true });
});

test('a program runs from its start to its bits', async () => {
  const results = await runOnTwin(ONE, 50);

  const result = results.get('c')!;
  assert.deepEqual([...results.keys()], ['c']);
  assert.equal(result.protocol, 'ThresholdedIQIntegration');
  assert.equal(result.binMode, 'append');
  assert.equal(result.repetitions, 50);
  assert.ok(result.kind === 'thresholded');
  assert.deepEqual(result.values, Array(50).fill(1));
});

test('a run is stopped while it is waited for', async () => {
  const instructions = await compileForCluster(ONE);
  using twin = await Twin.start(chip, wiring);
  using cluster = await Cluster.connect(twin.clusterAddress);
  await cluster.prepare(instructions);
  await cluster.arm(instructions);
  // It runs until the sequencer that it synchronizes with, which is not started.
  await cluster.startSequencer(2, 0);
  const waiting = cluster.waitDone(instructions);
  setTimeout(() => cluster.stopRun(), 50);

  await assert.rejects(waiting, (error) => error instanceof ControlError && error.kind === 'stopped');

  assert.deepEqual([...(await cluster.run(instructions)).keys()], ['c']);
});

test('two entangled qubits measure the same nearly always', async () => {
  const results = await runOnTwin(readFileSync(PROGRAM_PATH, 'utf8'), 200, { seed: 7 });

  const [first, second] = [results.get('c[0]')!, results.get('c[1]')!];
  assert.ok(first.kind === 'thresholded' && second.kind === 'thresholded');
  const ones = first.values.filter((bit) => bit === 1).length;
  const equal = first.values.filter((bit, run) => bit === second.values[run]).length;
  assert.ok(ones > 60 && ones < 140, `${ones} ones`);
  assert.ok(equal > 170, `${equal} equal`);
});

test('runs asked for at one time each get the results of their own program', async () => {
  const one = await compileForCluster(ONE, { repetitions: 20 });
  const zero = await compileForCluster(ONE.replace('x q;', ''), { repetitions: 20 });
  using twin = await Twin.start(chip, wiring, { seed: 7 });
  using cluster = await Cluster.connect(twin.clusterAddress);

  const runs = [cluster.run(one), cluster.run(zero), cluster.run(one), cluster.run(zero)];
  const results = await Promise.all(runs);

  for (const [index, bit] of [1, 0, 1, 0].entries()) {
    const result = results[index]!.get('c')!;
    assert.ok(result.kind === 'thresholded');
    assert.deepEqual(result.values, Array(20).fill(bit));
  }
});

test('a call that fails does not keep the next one from being made', async () => {
  const instructions = await compileForCluster(ONE);
  using twin = await Twin.start(chip, wiring);
  using cluster = await Cluster.connect(twin.clusterAddress);

  const failed = cluster.getResults(instructions);
  const identity = cluster.getIdentity();

  await assert.rejects(failed, { name: 'ControlError', kind: 'protocol' });
  assert.equal((await identity).manufacturer, 'Qblox');
});

test('a run whose cluster is closed meanwhile is refused', async () => {
  const instructions = await compileForCluster(ONE);
  using twin = await Twin.start(chip, wiring);
  const cluster = await Cluster.connect(twin.clusterAddress);

  const runs = Promise.allSettled([cluster.run(instructions), cluster.run(instructions)]);
  setImmediate(() => cluster.close());

  for (const run of await runs) {
    assert.ok(run.status === 'rejected');
    assert.match(String(run.reason), /ControlError: invalid input: the cluster is closed/);
  }
});

test('a call is refused alike if the cluster is closed before the library begins it', async () => {
  using twin = await Twin.start(chip, wiring);
  const cluster = await Cluster.connect(twin.clusterAddress);
  // As many long calls run at once as there are processors, and no fewer than four: with that
  // many compiling, the next call is not begun.
  const program = ONE + '// a comment\n'.repeat(1_000_000);
  const busyCount = Math.max(4, availableParallelism());
  const busy = Array.from({ length: busyCount }, () => compileForCluster(program));

  const identity = cluster.getIdentity();
  setImmediate(() => cluster.close());

  await assert.rejects(identity, { name: 'ControlError', message: /the cluster is closed/ });
  await Promise.all(busy);
});

test('a point of the IQ plane has a real and an imaginary part', async () => {
  const results = await runOnTwin(READ_POINT, 4);

  const result = results.get('point')!;
  assert.equal(result.kind, 'iq');
  assert.ok(result.kind === 'iq' && result.values.length === 4);
  assert.ok(result.values.every(({ re, im }) => Math.hypot(re, im) > 0));
});

test('twins of one seed measure the same', async () => {
  const first = await runOnTwin(ONE, 20, { seed: 7 });
  const second = await runOnTwin(ONE, 20, { seed: 7n });

  assert.deepEqual(first, second);
});

test('a slot has the module it is told to', async () => {
  using twin = await Twin.start(chip, wiring, { modules: new Map([[8, 'QTM']]) });
  using cluster = await Cluster.connect(twin.clusterAddress);

  assert.equal((await cluster.getModules()).get(8)?.model, 'cluster_qtm');
});

test('a chip and its wiring are read from TOML and written as JSON', () => {
  assert.ok('q0' in JSON.parse(chip.toJson()).transmons);
  assert.ok('q0' in JSON.parse(wiring.toJson()).drives);
  assert.throws(() => Chip.fromToml('transmons = 3'), { kind: 'invalid input' });
  assert.throws(() => Wiring.fromToml('drives = 3'), { kind: 'invalid input' });
});

test('a cluster that is closed, or not there, is an error', async () => {
  const twin = await Twin.start(chip, wiring);
  const cluster = await Cluster.connect(twin.clusterAddress);
  cluster.close();
  cluster.close();

  const closed = { name: 'ControlError', message: /the cluster is closed/ };
  await assert.rejects(cluster.getIdentity(), closed);

  twin.stop();
  twin.stop();
  await assert.rejects(
    Cluster.connect(twin.clusterAddress, { timeout: 1 }),
    (error) => error instanceof ControlError && error.kind === 'connection',
  );
});

test('what cannot be used is refused before a cluster or a twin has it', async () => {
  const invalid = { name: 'ControlError', kind: 'invalid input' };

  for (const timeout of [0, -1, Number.NaN, Number.POSITIVE_INFINITY, 1e9]) {
    await assert.rejects(Cluster.connect('localhost:1', { timeout }), invalid, String(timeout));
  }
  await assert.rejects(Cluster.connect(5 as never), invalid);
  await assert.rejects(Twin.start(wiring as never, wiring), invalid);
  await assert.rejects(Twin.start(chip, wiring, { port: 70_000 }), invalid);
  await assert.rejects(Twin.start(chip, wiring, { seed: -1 }), invalid);
  const modules = new Map([[2, 'QXM']]) as never;
  await assert.rejects(Twin.start(chip, wiring, { modules }), invalid);
  await assert.rejects(Twin.start(chip, wiring, { colour: 1 } as never), invalid);
});
