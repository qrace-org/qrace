// This code is part of rfqontrol.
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

/** The collector of the runtime the tests run on. */

import assert from 'node:assert/strict';

/**
 * Gives the function that collects now what nobody holds: Bun's own, or else the `gc` that
 * Node and Deno have when they are run with `--expose-gc`.
 */
export function getCollector(): () => void {
  const bun = (globalThis as { Bun?: { gc(isFull: boolean): void } }).Bun;
  if (bun !== undefined) {
    return () => bun.gc(true);
  }
  const collect = (globalThis as { gc?: () => void }).gc;
  assert.ok(collect, 'run with --expose-gc');
  return collect;
}
