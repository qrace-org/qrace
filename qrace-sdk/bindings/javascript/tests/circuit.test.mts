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
import { fileURLToPath } from 'node:url';

import { AlqontrolError, QuantumCircuit } from '@placeholder/alqontrol';

import { newBellPair } from './utils/circuits.mts';

const PARAMETRIC_PROGRAM = 'input float theta; input float phi; qubit q; rx(theta) q; rz(phi) q;';

test('a circuit is made with as many qubits and bits as it is given', () => {
  const circuit = new QuantumCircuit(3, 2);

  assert.equal(circuit.numQubits, 3);
  assert.equal(circuit.numClbits, 2);
  assert.deepEqual(circuit.qregs, [{ name: 'q', size: 3 }]);
  assert.deepEqual(circuit.cregs, [{ name: 'c', size: 2 }]);
});

test('registers are added to a circuit of none', () => {
  const circuit = new QuantumCircuit();
  circuit.addQuantumRegister(2, 'data');
  circuit.addQuantumRegister(1, 'ancilla');
  circuit.addClassicalRegister(1, 'flag');

  assert.deepEqual(circuit.qregs, [
    { name: 'data', size: 2 },
    { name: 'ancilla', size: 1 },
  ]);
  assert.deepEqual(circuit.cregs, [{ name: 'flag', size: 1 }]);
});

test('a circuit is read from a file', () => {
  const path = fileURLToPath(new URL('../../../examples/bell.qasm', import.meta.url));

  assert.deepEqual(QuantumCircuit.fromQasmFile(path).countOps(), newBellPair().countOps());
});

test('a mistake in a program is thrown with its line and column', () => {
  assert.throws(
    () => QuantumCircuit.fromQasm('qubit q;\n\n  ¤'),
    (error) => {
      assert.ok(error instanceof AlqontrolError);
      assert.equal(error.name, 'AlqontrolError');
      assert.equal(error.kind, 'invalid input');
      assert.equal(error.line, 3);
      assert.equal(error.column, 3);
      assert.match(error.message, /unexpected character '¤'/);
      return true;
    },
  );
});

test('a gate on a qubit the circuit lacks is refused and leaves it as it was', () => {
  const circuit = new QuantumCircuit(2);

  assert.throws(() => circuit.h(2), /there is no qubit 2: the circuit has 2/);

  assert.equal(circuit.size(), 0);
});

test('a list of qubits is measured into a list of as many bits', () => {
  const circuit = new QuantumCircuit(2, 2);
  circuit.measure([0, 1], [1, 0]);

  assert.match(circuit.toQasm(), /c\[1\] = measure q\[0\];\nc\[0\] = measure q\[1\];/);
  assert.throws(() => circuit.measure([0, 1], [0]), /2 qubits cannot be measured into 1 bits/);
});

test('lists that cannot be changed are taken', () => {
  const qubits = [0, 1] as const;
  const circuit = new QuantumCircuit(2, 2);

  circuit.append('cx', [] as const, qubits);
  circuit.delay(1, qubits, 'ns');
  circuit.measure(qubits, qubits);

  assert.equal(circuit.size(), 4);
});

test('a name in an angle is a new parameter of the circuit', () => {
  const circuit = new QuantumCircuit(1);

  circuit.rx('2 * theta', 0);
  circuit.u('theta', 1e-7, 'phi', 0);

  assert.deepEqual(circuit.parameters, ['theta', 'phi']);
  assert.match(circuit.toQasm(), /rx\(2 \* theta\) q\[0\];\nU\(theta, 1e-7, phi\) q\[0\];/);
  assert.throws(() => circuit.u('theta', Number.NaN, 0, 0), /'NaN' is no angle/);
});

test('a parameter is given a value in a new circuit', () => {
  const circuit = QuantumCircuit.fromQasm(PARAMETRIC_PROGRAM);
  assert.deepEqual(circuit.parameters, ['theta', 'phi']);

  const assigned = circuit.assignParameters({ phi: 0.5 });

  assert.deepEqual(assigned.parameters, ['theta']);
  assert.deepEqual(circuit.parameters, ['theta', 'phi']);
  assert.throws(() => circuit.assignParameters({ lam: 1 }), /no input named 'lam'/);
});

test('a copy is apart from its circuit', () => {
  const circuit = newBellPair();
  const copy = circuit.copy();
  circuit.x(0);

  assert.deepEqual(copy.toQasm(), newBellPair().toQasm());
});

test('a circuit made of others leaves them as they are', () => {
  const circuit = new QuantumCircuit(3);
  circuit.h(0);
  const flip = new QuantumCircuit(1);
  flip.x(0);

  const composed = circuit.compose(flip.control(), [2, 0]).compose(flip, 1);

  assert.match(composed.toQasm(), /h q\[0\];\ncx q\[2\], q\[0\];\nx q\[1\];/);
  assert.equal(circuit.size(), 1);
  assert.equal(flip.numQubits, 1);
});

test('a circuit is closed at the end of its block, and refused after', () => {
  let closed;
  {
    using circuit = new QuantumCircuit(1);
    closed = circuit;
  }

  closed.close();
  const refusal = { name: 'AlqontrolError', message: 'invalid input: the circuit is closed' };
  assert.throws(() => closed.h(0), refusal);
  assert.throws(() => closed.measure([], []), refusal);
});
