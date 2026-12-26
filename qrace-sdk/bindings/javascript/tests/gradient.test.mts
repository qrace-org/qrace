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
import { setImmediate } from 'node:timers/promises';

import {
  QuantumCircuit,
  SparsePauliOp,
  getGradient,
  realAmplitudes,
} from '@placeholder/alqontrol';

/** Its state is expected to measure `cos(a) * cos(b)` of ZZ. */
const TWO_ANGLES = 'input float a; input float b; qubit[2] q; rx(a) q[0]; ry(b) q[1];';
const ENERGY = SparsePauliOp.fromList([['ZZ', 2]]);

test('a gradient has a number a parameter, in the order of the circuit', async () => {
  const circuit = QuantumCircuit.fromQasm(TWO_ANGLES);

  const gradient = await getGradient(circuit, { b: 0.3, a: 0.7 }, ENERGY);

  assert.ok(gradient instanceof Float64Array);
  assert.equal(gradient.length, 2);
  assert.ok(Math.abs(gradient[0]! + 2 * Math.sin(0.7) * Math.cos(0.3)) < 1e-8);
  assert.ok(Math.abs(gradient[1]! + 2 * Math.cos(0.7) * Math.sin(0.3)) < 1e-8);
});

test('a gradient is worked out off the event loop, of what may be used meanwhile', async () => {
  const ansatz = realAmplitudes(16, 'reverse_linear', 6);
  const observable = SparsePauliOp.fromList([['Z'.repeat(16), 1]]);
  const values = Object.fromEntries(ansatz.parameters.map((name, index) => [name, index / 10]));
  const expected = await getGradient(ansatz, values, observable);

  const running = getGradient(ansatz, values, observable);
  ansatz.h(0);
  observable.toList();
  ansatz.close();
  observable.close();
  const first = await Promise.race([
    running.then(() => 'the gradient'),
    setImmediate('the event loop'),
  ]);

  assert.equal(first, 'the event loop');
  assert.deepEqual(await running, expected);
});

test('what has no gradient is refused by its promise', async () => {
  const circuit = QuantumCircuit.fromQasm(TWO_ANGLES);
  const measured = QuantumCircuit.fromQasm('input float a; qubit q; rx(a) q; measure q; h q;');
  const values = { a: 0.7, b: 0.3 };
  const nothing = null as never;

  await assert.rejects(getGradient(circuit, { a: 0.7 }, ENERGY), { kind: 'invalid input' });
  await assert.rejects(getGradient(measured, { a: 0.7 }, SparsePauliOp.fromList([['Z', 1]])), {
    kind: 'invalid input',
  });
  await assert.rejects(getGradient(nothing, values, ENERGY), /circuit must be a QuantumCircuit/);
  await assert.rejects(getGradient(circuit, nothing, ENERGY), /values must be a plain object/);
  await assert.rejects(getGradient(circuit, values, nothing), /observable must be a SparsePau/);
  await assert.rejects(
    getGradient(circuit, { a: '1' as never, b: 1 }, ENERGY),
    /the value of 'a' must be a number, not "1"/,
  );
});
