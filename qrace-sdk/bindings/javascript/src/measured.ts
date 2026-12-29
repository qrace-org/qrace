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

import type { QraceMeasuredBits } from '../generated/qrace/index.js';
import { checkInstance, checkNumbers, checkPlainObject, checkText } from './arguments.js';
import { QuantumCircuit } from './circuit.js';
import { type Counts, readCounts } from './counts.js';
import { native } from './native.js';

/**
 * What each bit of a circuit was measured as, by its name: a 0 or a 1 for every measurement into
 * it, shot by shot, as qrace-control gives it.
 */
export type MeasuredBits = Record<string, readonly number[] | Float64Array>;

/**
 * Counts what the bits of a circuit were at the end of each shot, where a device ran it:
 * `getCountsOfShots(circuit, { 'c[0]': [0, 1, 1] })`. The circuit is the one that ran, as
 * `transpile` gave it, and the keys are those a simulation counts under.
 */
export function getCountsOfShots(circuit: QuantumCircuit, measured: MeasuredBits): Counts {
  const ran = checkInstance(circuit, QuantumCircuit, 'circuit').handle;
  using bits = writeMeasuredBits(measured);
  using counts = native.getCountsOfShots(ran, bits);
  return readCounts(counts);
}

/** Copies measured bits into the library, for the caller to close. */
function writeMeasuredBits(measured: MeasuredBits): QraceMeasuredBits {
  const handle = native.measuredBitsNew();
  for (const [name, values] of Object.entries(checkPlainObject(measured, 'measured'))) {
    const numbers = readValues(values, name);
    native.measuredBitsSet(handle, checkText(name, 'the name of a bit'), numbers);
  }
  return handle;
}

function readValues(values: unknown, name: string): number[] {
  if (values instanceof Float64Array) {
    return Array.from(values);
  }
  return checkNumbers(values, `the values of '${name}'`, `a value of '${name}'`);
}
