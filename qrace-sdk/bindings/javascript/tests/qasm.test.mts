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

import { convertQasm2, formatQasm, version } from '@placeholder/alqontrol';

import packageJson from '../package.json' with { type: 'json' };

test('a program is formatted', () => {
  assert.equal(formatQasm('qubit   q;h    q;'), 'qubit q;\nh q;\n');
});

test('an OpenQASM 2 program is written as OpenQASM 3', () => {
  const converted = convertQasm2('OPENQASM 2.0;\ninclude "qelib1.inc";');

  assert.equal(converted, 'OPENQASM 3.0;\ninclude "stdgates.inc";');
});

test('the package has the version of the library', () => {
  assert.equal(packageJson.version, version);
});
