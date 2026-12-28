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
import { readFileSync, readdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const NATIVE = new URL('../native/', import.meta.url);
const REPOSITORY = fileURLToPath(new URL('../../../', import.meta.url));

test('an addon says nothing of the folders it was built in', () => {
  const cargoHome = process.env.CARGO_HOME ?? `${homedir()}/.cargo`;

  for (const system of readdirSync(NATIVE)) {
    const addon = readFileSync(new URL(`${system}/alqontrol.node`, NATIVE));
    for (const folder of [REPOSITORY, `${homedir()}/`, `${cargoHome}/`]) {
      assert.ok(!addon.includes(folder), `the addon for ${system} has ${folder} in it`);
    }
  }
});
