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

/** What a program declares, mirroring `test_inspect_program.py` of the Python package. */

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { inspectProgram, RfqontrolError } from '@placeholder/rfqontrol';

test('it reports what is declared', async () => {
  const program = `OPENQASM 3.0;
include "stdgates.inc";
include "mine.inc";
defcalgrammar "openpulse";
const int n = 100000000;
qubit[n] q;
qreg r[2];
bit c;
output bit[3] d;
cal { extern constant(complex, duration) -> waveform; }
defcal measure $3 -> bit { bit m; return m; }
defcal rx(angle[32] theta) a { }
if (true) { bit[5] local; x $7; }
`;

  const summary = await inspectProgram(program, { includes: { 'mine.inc': 'creg e[4]; x $9;' } });

  assert.deepEqual(summary.qubitRegisters, [
    { name: 'q', size: 100_000_000, isGlobal: true },
    { name: 'r', size: 2, isGlobal: true },
  ]);
  assert.deepEqual(summary.bitRegisters, [
    { name: 'e', size: 4, isGlobal: true },
    { name: 'c', size: 1, isGlobal: true },
    { name: 'd', size: 3, isGlobal: true },
    { name: 'm', size: 1, isGlobal: false },
    { name: 'local', size: 5, isGlobal: false },
  ]);
  assert.equal(summary.highestHardwareQubit, 9);
  assert.deepEqual(summary.calibrations, [
    { name: 'measure', qubits: ['$3'], argumentCount: 0, hasResult: true },
    { name: 'rx', qubits: ['a'], argumentCount: 1, hasResult: false },
  ]);
  assert.deepEqual(summary.externs, [{ name: 'constant', argumentCount: 2 }]);
});

test('it sees the hardware qubits of calibrations and reports none without any', async () => {
  assert.equal((await inspectProgram('cal { barrier $12; }')).highestHardwareQubit, 12);
  assert.equal('highestHardwareQubit' in (await inspectProgram('qubit q;')), false);
});

test('what cannot be read is refused', async () => {
  const refused = [
    () => inspectProgram('qubit['),
    () => inspectProgram('bit[1.5] c;'),
    () => inspectProgram('include "none.inc";'),
    () => inspectProgram(1 as never),
    () => inspectProgram('qubit q;', { inputs: {} } as never),
  ];

  for (const call of refused) {
    await assert.rejects(call, (error) => error instanceof RfqontrolError && error.kind === 'invalid input');
  }
});

test('it reports the frames that calibrations name', async () => {
  const program = `OPENQASM 3.0;
defcalgrammar "openpulse";
qubit[2] q;
defcal x a { play(q12_drive, scale(constant(0.1, 8ns), get_scale(other))); }
cal {
    barrier q12_drive, q, $1, blob;
    if (true) { delay[8ns] q13_drive; }
    bit c = capture_v1(q12_readout, 1us);
    shift_phase(q12_drive, 1.0);
}
barrier q;
`;

  const { frames } = await inspectProgram(program);

  assert.deepEqual(frames, ['q12_drive', 'other', 'blob', 'q13_drive', 'q12_readout']);
});
