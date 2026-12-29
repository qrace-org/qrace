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

import type { QraceCounts } from '../generated/qrace/index.js';
import { checkBigCount, checkText, describe, refuse } from './arguments.js';
import { native } from './native.js';

/**
 * How many shots measured each value of the bits. A key has a character a bit, the first bit
 * last: a circuit that flips qubit 0 of two and measures both counts `01`.
 */
export type Counts = Map<string, number>;

/**
 * Copies counts out of the library.
 *
 * @internal
 */
export function readCounts(handle: QraceCounts): Counts {
  const counts: Counts = new Map();
  const keyCount = native.countsGetCount(handle);
  for (let index = 0; index < keyCount; index++) {
    const entry = native.countsGet(handle, index);
    counts.set(entry.key!, Number(entry.count));
  }
  return counts;
}

/**
 * Copies counts into the library, for the caller to close.
 *
 * @internal
 */
export function writeCounts(counts: ReadonlyMap<string, number | bigint>): QraceCounts {
  if (!(counts instanceof Map)) {
    throw refuse(`counts must be a Map of keys to numbers, not ${describe(counts)}`);
  }
  const keys: string[] = [];
  const values: bigint[] = [];
  for (const [key, value] of counts) {
    keys.push(checkText(key, 'a key of counts'));
    values.push(checkBigCount(value, `the count of '${key}'`));
  }
  return native.countsFromList(keys, values);
}
