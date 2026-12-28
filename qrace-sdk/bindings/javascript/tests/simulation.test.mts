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
import { test } from 'node:test';

import {
  AlqontrolError,
  QuantumCircuit,
  SparsePauliOp,
  Statevector,
  estimateExpectationValue,
  getExpectationValue,
  getExpectationValueOfCounts,
  getStatevector,
  simulate,
} from '@placeholder/alqontrol';

import { newBellPair } from './utils/circuits.mts';

const LONG_RUN = { shots: 1_000_000, noise: { bitFlip: 0.01 } };

test('a Bell pair is measured alike, and a seed gives the same counts again', async () => {
  const circuit = newBellPair();

  const result = await simulate(circuit, { shots: 1000 });
  const again = await simulate(circuit, { shots: 1000, seed: result.seed });

  const counts = result.getCounts();
  assert.deepEqual([...counts.keys()], ['00', '11']);
  assert.equal(counts.get('00')! + counts.get('11')!, 1000);
  assert.equal(result.shots, 1000);
  assert.deepEqual(again.getCounts(), counts);
});

test('counts that are changed are not those of the result', async () => {
  const result = await simulate(newBellPair(), { shots: 10, seed: 1 });
  const expected = result.getCounts();

  result.getCounts().clear();

  assert.deepEqual(result.getCounts(), expected);
});

test('a simulation without options has 1024 shots', async () => {
  const result = await simulate(newBellPair());

  assert.equal(result.shots, 1024);
});

test('noise is in what is counted', async () => {
  const circuit = new QuantumCircuit(1, 1);
  circuit.measure(0, 0);

  const always = await simulate(circuit, { shots: 100, noise: { readout0As1: 1 } });

  assert.deepEqual(always.getCounts(), new Map([['1', 100]]));
});

test('some gates and qubits have noise of their own', async () => {
  const circuit = new QuantumCircuit(2);
  circuit.x(0);
  circuit.x(1);
  circuit.cx(0, 1);
  circuit.measureAll();
  const flip = { gate: 'x', qubits: [0], noise: { bitFlip: 1 } };
  const pair = { qubits: [1, 0], noise: { depolarizingPair: 1 } };

  const flipped = await simulate(circuit, { shots: 100, noise: { local: [flip] } });
  const mixed = await simulate(circuit, { shots: 100, noise: { local: [flip, pair] } });

  assert.deepEqual(flipped.getCounts(), new Map([['10', 100]]));
  assert.equal(mixed.getCounts().size, 4);
});

test('an observable is estimated on noisy qubits', async () => {
  const circuit = new QuantumCircuit(1);
  circuit.h(0);
  const observable = SparsePauliOp.fromList([['X', 1]]);

  const value = await estimateExpectationValue(circuit, observable, {
    shots: 10,
    noise: { phaseFlip: 1 },
  });

  assert.ok(Math.abs(value + 1) < 1e-12);
});

test('what a simulation refuses is thrown by its promise', async () => {
  const circuit = newBellPair();

  await assert.rejects(simulate(circuit, { shots: 0 }), /needs 1 shot or more/);
  await assert.rejects(simulate(circuit, { noise: { bitFlip: 2 } }), /from 0 to 1, and not 2/);
  // Clifford gates alone would be simulated on any number of qubits.
  circuit.t(0);
  await assert.rejects(simulate(circuit, { maxQubits: 1 }), (error) => {
    return error instanceof AlqontrolError && error.kind === 'unsupported';
  });
});

test('the event loop goes on while a circuit is simulated', async () => {
  let ticks = 0;
  const timer = setInterval(() => ticks++, 1);

  await simulate(newBellPair(), LONG_RUN);

  clearInterval(timer);
  assert.ok(ticks > 5, `the event loop turned ${ticks} times`);
});

test('a circuit changed or closed while it is simulated is counted as it was', async () => {
  const circuit = newBellPair();
  const expected = await simulate(circuit, { ...LONG_RUN, seed: 1 });

  const running = simulate(circuit, { ...LONG_RUN, seed: 1 });
  circuit.measureAll();
  circuit.close();

  assert.deepEqual((await running).getCounts(), expected.getCounts());
});

test('a state gives its amplitudes and probabilities', async () => {
  const circuit = new QuantumCircuit(2);
  circuit.x(0);

  using state = await getStatevector(circuit);

  assert.equal(state.numQubits, 2);
  assert.deepEqual(state.amplitudes()[1], { re: 1, im: 0 });
  assert.deepEqual(state.amplitude(1), { re: 1, im: 0 });
  assert.throws(() => state.amplitude(4), /there is no amplitude 4: the state has 4/);
  assert.deepEqual(state.probabilities(), new Float64Array([0, 1, 0, 0]));
  assert.deepEqual(state.probabilitiesDict(), new Map([['01', 1]]));
});

test('a state goes on from a label and is measured', async () => {
  const circuit = new QuantumCircuit(2);
  circuit.cx(1, 0);
  using label = Statevector.fromLabel('+0');
  using bell = await label.evolve(circuit);

  const counts = await bell.sampleCounts(1000, { seed: 7 });
  const { value, state: after } = await bell.measure([1], { seed: 3 });

  assert.deepEqual([...counts.keys()], ['00', '11']);
  assert.equal(Number(counts.get('00')) + Number(counts.get('11')), 1000);
  assert.deepEqual(await bell.sampleCounts(1000, { seed: 7 }), counts);
  assert.deepEqual([...after.probabilitiesDict().keys()], [value.repeat(2)]);
  assert.equal((await after.measure()).value, value.repeat(2));
  assert.equal(bell.probabilitiesDict().size, 2);
  assert.throws(() => Statevector.fromLabel('0x'), /'0x' has 'x'/);
  await assert.rejects(bell.sampleCounts(-1), { kind: 'invalid input' });
  await assert.rejects(bell.measure([2]), /there is no qubit 2/);
});

test('states that nobody closes are collected before they pile up', async () => {
  const stateCount = 100;
  let collectedCount = 0;
  const registry = new FinalizationRegistry(() => {
    collectedCount += 1;
  });

  for (let index = 0; index < stateCount; index++) {
    registry.register(Statevector.fromLabel('+'.repeat(18)), index);
    await new Promise(setImmediate);
  }

  assert.ok(collectedCount > stateCount / 2, `${collectedCount} of ${stateCount} were collected`);
});

test('a state of many qubits gives what fits in memory, and refuses the rest', async () => {
  const circuit = new QuantumCircuit(21);
  circuit.x(20);

  using state = await getStatevector(circuit);

  const refusal = {
    name: 'AlqontrolError',
    kind: 'unsupported',
    message: /for 20 qubits at most, and the state has 21: use probabilities\(\), or amplitude/,
  };
  assert.throws(() => state.amplitudes(), refusal);
  assert.throws(() => state.probabilitiesDict(), refusal);
  const probabilities = state.probabilities();
  assert.equal(probabilities.length, 2 ** 21);
  assert.equal(probabilities.indexOf(1), 2 ** 20);
  assert.deepEqual(state.amplitude(2 ** 20), { re: 1, im: 0 });
});

test('the memory of a state nobody closed is given back', async () => {
  const collectGarbage = globalThis.gc;
  assert.ok(collectGarbage, 'the tests run with --expose-gc');
  // Each state takes 16 MiB, so all of them 640 MiB.
  const circuit = new QuantumCircuit(20);
  const memoryBefore = process.memoryUsage().rss;

  for (let round = 0; round < 40; round++) {
    await getStatevector(circuit);
    collectGarbage();
  }

  const growth = process.memoryUsage().rss - memoryBefore;
  assert.ok(growth < 200 * 1024 ** 2, `the process grew by ${growth} bytes`);
});

test('an observable is asked of a state and of counts', async () => {
  const circuit = new QuantumCircuit(2);
  circuit.h(0);
  circuit.cx(0, 1);
  using state = await getStatevector(circuit);
  using observable = SparsePauliOp.fromList([
    ['ZZ', 1],
    ['XX', 0.5],
  ]);
  using parity = SparsePauliOp.fromList([['ZZ', 1]]);
  const measured = new Map([
    ['00', 60],
    ['01', 10],
    ['11', 30],
  ]);

  assert.equal(observable.numQubits, 2);
  assert.deepEqual(observable.toList(), [
    ['ZZ', 1],
    ['XX', 0.5],
  ]);
  assert.ok(Math.abs(state.expectationValue(observable) - 1.5) < 1e-12);
  assert.ok(Math.abs(getExpectationValueOfCounts(measured, parity) - 0.8) < 1e-12);
});

test('a circuit of 500 qubits has an expectation value, though no state', async () => {
  const circuit = new QuantumCircuit(500);
  circuit.h(0);
  for (let qubit = 0; qubit < 499; qubit++) {
    circuit.cx(qubit, qubit + 1);
  }
  const parity = SparsePauliOp.fromList([['X'.repeat(500), 2]]);

  const running = getExpectationValue(circuit, parity);
  circuit.t(0);
  parity.toList();
  parity.close();

  assert.equal(await running, 2);
  // A state of 500 qubits fits in no memory, and a `t` needs one.
  const same = SparsePauliOp.fromList([['X'.repeat(500), 2]]);
  await assert.rejects(getExpectationValue(circuit, same), { kind: 'unsupported' });
});
