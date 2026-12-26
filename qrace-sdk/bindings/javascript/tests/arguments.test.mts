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
  QuantumCircuit,
  type SimulationOptions,
  SimulationResult,
  SparsePauliOp,
  Statevector,
  drawHistogramSvg,
  formatQasm,
  getExpectationValue,
  getExpectationValueOfCounts,
  getStatevector,
  simulate,
} from '@placeholder/alqontrol';

import { newBellPair } from './utils/circuits.mts';

/** Values that JavaScript would turn into a number of shots, and so run something else. */
const WRONG_SHOTS = [true, '10', [5], 1.5, -1, NaN, 2 ** 53, null, -1n, 2n ** 64n];

for (const shots of WRONG_SHOTS) {
  test(`a number of shots that is ${typeof shots} ${shots} is refused`, async () => {
    await assertOptionsRefused({ shots }, /shots must be a whole number from 0/);
  });
}

test('a seed that is not a whole number is refused, and one past 2^53 is a bigint', async () => {
  const circuit = newBellPair();
  const seed = 2n ** 53n + 1n;

  await assertOptionsRefused({ seed: '' }, /seed must be .*, not ""/);
  await assertOptionsRefused({ seed: 2 ** 53 }, /seed must be .*, not 9007199254740992/);
  assert.equal((await simulate(circuit, { seed, shots: 10n })).seed, seed);
});

test('options and noise are plain objects of the names they have', async () => {
  await assertOptionsRefused(null, /options must be a plain object, not null/);
  await assertOptionsRefused(new Map(), /plain object, not an object of the class Map/);
  await assertOptionsRefused({ shot: 5 }, /options has no 'shot', only shots, seed/);
  await assertOptionsRefused({ maxQubits: '3' }, /maxQubits must be a whole .*, not "3"/);
  await assertOptionsRefused({ noise: 5 }, /noise must be a plain object, not 5/);
  await assertOptionsRefused({ noise: { bitflip: 1 } }, /noise has no 'bitflip', only bitFlip/);
  await assertOptionsRefused({ noise: { bitFlip: '1' } }, /noise.bitFlip must be .*, not "1"/);
  await assertOptionsRefused({ noise: { bitFlip: null } }, /noise.bitFlip must be .*, not null/);
  await assertOptionsRefused(
    { noise: { relaxation: { t1: 1, t2: 1, seconds: 1 } } },
    /noise.relaxation has no 'seconds'/,
  );
  await assertOptionsRefused(
    { noise: { relaxation: { t1: 1, t2: 1 } } },
    /noise.relaxation.gateSeconds must be a number, not undefined/,
  );
});

test('an option that is undefined is left out', async () => {
  const options = { shots: undefined, noise: { bitFlip: undefined } };

  assert.equal((await simulate(newBellPair(), options as never)).shots, 1024);
});

test('values of parameters are a plain object of numbers', () => {
  const circuit = QuantumCircuit.fromQasm('input float theta; qubit q; rx(theta) q;');
  const wrongValues = [new Map([['theta', 1]]), 5, null, [1], { theta: '1' }, { theta: true }];

  for (const wrong of wrongValues) {
    assertRefused(() => circuit.assignParameters(wrong as never), /value/);
  }
});

test('counts are a Map of texts to whole numbers', () => {
  const observable = SparsePauliOp.fromList([['Z', 1]]);

  for (const wrong of ['3', true, 1.5, -1, undefined]) {
    const counts = new Map([['0', wrong]]) as unknown as Map<string, number>;
    assertRefused(() => drawHistogramSvg(counts), /the count of '0' must be a whole number/);
    assertRefused(() => getExpectationValueOfCounts(counts, observable), /the count of '0'/);
  }
  const plainObject = { '0': 3 } as unknown as Map<string, number>;
  assertRefused(() => drawHistogramSvg(plainObject), /counts must be a Map .* a plain object/);
  assert.equal(getExpectationValueOfCounts(new Map([['0', 3n]]), observable), 1);
});

test('what is no circuit, observable or text is refused by the name of the argument', async () => {
  const nothing = null as never;
  using state = await getStatevector(new QuantumCircuit(1));

  await assert.rejects(simulate(nothing), {
    name: 'AlqontrolError',
    kind: 'invalid input',
    message: 'invalid input: circuit must be a QuantumCircuit, not null',
  });
  await assert.rejects(getStatevector(nothing), /circuit must be a QuantumCircuit, not null/);
  await assert.rejects(getExpectationValue(nothing, nothing), /circuit must be a QuantumCircuit/);
  const one = new QuantumCircuit(1);
  await assert.rejects(getExpectationValue(one, nothing), /observable must be a SparsePauliOp/);
  assertRefused(() => state.expectationValue(nothing), /observable must be a SparsePauliOp/);
  assertRefused(() => QuantumCircuit.fromQasm(nothing), /qasm must be a text, not null/);
  assertRefused(() => QuantumCircuit.fromQasmFile(nothing), /path must be a text, not null/);
  assertRefused(() => formatQasm(nothing), /qasm must be a text, not null/);
  assertRefused(() => formatQasm('qubit q;\0'), /qasm has a zero byte in it/);
  assertRefused(() => SparsePauliOp.fromList(nothing), /list must be an array, not null/);
  assertRefused(() => SparsePauliOp.fromList([['Z', nothing]]), /the coefficient of 'Z'/);
});

test('a number of a circuit that is of another type is refused by the gate it is for', () => {
  const circuit = new QuantumCircuit(2, 2);
  const missing = undefined as never;

  assertRefused(() => new QuantumCircuit(-1), /numQubits must be a whole number from 0, not -1/);
  assertRefused(() => new QuantumCircuit(1, 0.5), /numClbits must be .*, not 0.5/);
  assertRefused(() => circuit.h(missing), /a qubit of 'h' must be .*, not undefined/);
  assertRefused(() => circuit.rz(missing, 0), /an angle of 'rz' must be a number, not undefined/);
  assertRefused(() => circuit.measure('0' as never, 0), /a qubit to measure must be .*, not "0"/);
  assertRefused(() => circuit.barrier([0, 1] as never), /a qubit of a barrier .* an array/);
  assertRefused(() => circuit.delay(1, 0, missing), /unit must be a text, not undefined/);
  assertRefused(() => circuit.addQuantumRegister(1, missing), /name must be a text/);
  assertRefused(() => circuit.compose(missing), /other must be a QuantumCircuit, not undefined/);
  assertRefused(() => circuit.compose(circuit, [0, -1]), /a qubit to compose on .*, not -1/);
  assertRefused(() => circuit.control(1.5), /numCtrlQubits must be .*, not 1.5/);
  assertRefused(() => circuit.power(missing), /exponent must be .*, not undefined/);
  assertRefused(() => circuit.power(2 ** 31), /exponent must be .*, not 2147483648/);
  assertRefused(() => circuit.draw('text', { fold: 1.5 }), /fold must be .*, not 1.5/);
  assertRefused(() => circuit.draw('svg', { scale: '2' as never }), /scale must be a number/);
  assertRefused(() => circuit.draw('text', { width: 5 } as never), /options has no 'width'/);
  assert.equal(circuit.size(), 0);
});

test('what a function gives is not made with new', () => {
  for (const [type, origin] of [
    [Statevector, 'getStatevector'],
    [SimulationResult, 'simulate'],
    [SparsePauliOp, 'SparsePauliOp.fromList'],
  ] as const) {
    const Type = type as unknown as new () => unknown;
    assertRefused(() => new Type(), new RegExp(`a ${type.name} is not made with new: ${origin} `));
  }
});

test('a state and an observable that are closed are refused', async () => {
  const state = await getStatevector(new QuantumCircuit(1));
  const observable = SparsePauliOp.fromList([['Z', 1]]);
  state.close();
  observable.close();

  assertRefused(() => state.probabilities(), /the state is closed/);
  assertRefused(() => observable.toList(), /the observable is closed/);
});

async function assertOptionsRefused(options: unknown, message: RegExp): Promise<void> {
  const running = simulate(newBellPair(), options as SimulationOptions);
  await assert.rejects(running, { name: 'AlqontrolError', kind: 'invalid input', message });
}

function assertRefused(action: () => unknown, message: RegExp): void {
  assert.throws(action, { name: 'AlqontrolError', kind: 'invalid input', message });
}
