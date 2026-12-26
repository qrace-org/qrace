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

import { getCountsOfShots, type MeasuredBits } from '@placeholder/alqontrol';

import { newBellPair } from './utils/circuits.mts';

test('shots are counted from arrays of either kind', () => {
  const counts = getCountsOfShots(newBellPair(), {
    'c[0]': [0, 1, 1],
    'c[1]': new Float64Array([0, 1, 0]),
  });

  assert.deepEqual([...counts], [['00', 1], ['01', 1], ['11', 1]]);
});

test('what cannot be the measured values of a bit is refused by the name of the bit', () => {
  const missing = undefined as never;

  assert.throws(() => getCountsOfShots(missing, {}), /circuit must be a QuantumCircuit/);
  assertRefused(new Map(), /measured must be a plain object, not an object of the class Map/);
  assertRefused({ 'c[0]': 1 }, /the values of 'c\[0\]' must be an array, not 1/);
  assertRefused({ 'c[0]': [true] }, /a value of 'c\[0\]' must be a number, not true/);
  assertRefused({ 'c[0]': [NaN], 'c[1]': [0] }, /the bit 'c\[0\]' has the value NaN/);
});

function assertRefused(measured: unknown, message: RegExp): void {
  assert.throws(() => getCountsOfShots(newBellPair(), measured as MeasuredBits), {
    name: 'AlqontrolError',
    kind: 'invalid input',
    message,
  });
}
