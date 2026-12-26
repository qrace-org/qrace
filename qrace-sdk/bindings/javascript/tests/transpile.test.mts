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
  getStatevector,
  QuantumCircuit,
  Target,
  transpile,
  type TranspileOptions,
} from '@placeholder/alqontrol';

import { newBellPair } from './utils/circuits.mts';

const BASIS_GATES = ['rx', 'ry', 'rz', 'cz'];

test('a fitted circuit has the gates of the target only, on qubits it couples', async () => {
  const circuit = new QuantumCircuit(3);
  circuit.h(0);
  circuit.cx(0, 1);
  circuit.cx(0, 2);

  const fitted = await transpile(circuit, newRow(3), { shouldResetQubits: false });

  for (const name of fitted.circuit.countOps().keys()) {
    assert.ok(BASIS_GATES.includes(name), name);
  }
  assert.doesNotMatch(fitted.circuit.toQasm(), /cz \$0, \$2|cz \$2, \$0/);
  const probabilities = (await getStatevector(fitted.circuit)).probabilities();
  assert.ok(Math.abs(probabilities[0]! - 0.5) < 1e-9);
  assert.ok(Math.abs(probabilities[7]! - 0.5) < 1e-9);
});

test('a circuit and a target are used and closed while the circuit is fitted', async () => {
  const circuit = newBellPair();
  const target = newRow(2);
  const fitting = transpile(circuit, target);
  assert.deepEqual(target.couplingMap, [[0, 1]]);
  circuit.close();
  target.close();

  assert.deepEqual((await fitting).circuit.countOps().get('measure'), 2);
  await assert.rejects(transpile(newBellPair(), target), /the target is closed/);
});

test('what a target or its options cannot be is refused by name', async () => {
  const missing = undefined as never;

  assertRefused(() => new Target(-1, [], []), /numQubits must be a whole number/);
  assertRefused(() => new Target(2, missing, BASIS_GATES), /couplingMap must be an array/);
  assertRefused(() => new Target(2, [[0, 1]], missing), /basisGates must be an array/);
  assertRefused(() => new Target(2, [[0]] as never, []), /a pair of couplingMap has 2 .* not 1/);
  assertRefused(() => new Target(2, [[0, '1']] as never, []), /a qubit of couplingMap .* "1"/);
  assertRefused(() => new Target(2, [], [1] as never), /a gate of basisGates must be a text/);
  assertRefused(() => Target.fromDeviceConfig(missing), /text must be a text, not undefined/);
  assertRefused(() => Target.fromDeviceConfig('{'), /device/);
  await assert.rejects(transpile(newBellPair(), missing), /target must be a Target, not undefined/);
  await assertOptionsRefused({ optimizationLevel: 4 }, /optimizationLevel .* 0, 1, 2, 3, not 4/);
  await assertOptionsRefused({ initialLayout: [0, 1.5] }, /a qubit of initialLayout .* not 1.5/);
  await assertOptionsRefused({ initialLayout: [0, 0] }, /layout/);
  await assertOptionsRefused({ shouldResetQubits: 0 }, /shouldResetQubits must be true or false/);
  await assertOptionsRefused({ level: 1 }, /options has no 'level', only optimizationLevel/);
});

/** A device of qubits in a row, each coupled to the next. */
function newRow(numQubits: number): Target {
  const couplingMap: [number, number][] = [];
  for (let qubit = 1; qubit < numQubits; qubit++) {
    couplingMap.push([qubit - 1, qubit]);
  }
  return new Target(numQubits, couplingMap, BASIS_GATES);
}

async function assertOptionsRefused(options: unknown, message: RegExp): Promise<void> {
  const fitting = transpile(newBellPair(), newRow(2), options as TranspileOptions);
  await assert.rejects(fitting, { name: 'AlqontrolError', kind: 'invalid input', message });
}

function assertRefused(action: () => unknown, message: RegExp): void {
  assert.throws(action, { name: 'AlqontrolError', kind: 'invalid input', message });
}
