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
  type Complex,
  type Entanglement,
  QuantumCircuit,
  SparsePauliOp,
  adder,
  efficientSu2,
  getStatevector,
  groverOperator,
  groverOracle,
  multiplier,
  optimalNumIterations,
  phaseEstimation,
  prepareState,
  qaoaAnsatz,
  qft,
  realAmplitudes,
} from '@placeholder/alqontrol';

test('the Fourier transform of 0 has every value alike', async () => {
  const probabilities = await getProbabilities(qft(2));

  assert.deepEqual(probabilities, { '00': 0.25, '01': 0.25, '10': 0.25, '11': 0.25 });
});

test('a phase is estimated', async () => {
  const turn = new QuantumCircuit(1);
  turn.p((3 / 8) * 2 * Math.PI, 0);
  const start = new QuantumCircuit(4);
  start.x(3);

  const probabilities = await getProbabilities(start.compose(phaseEstimation(3, turn)));

  assert.deepEqual(probabilities, { '1011': 1 });
});

test('a search finds the value that is marked, from either start', async () => {
  const start = new QuantumCircuit(2);
  start.h(0);
  start.h(1);
  const oracle = groverOracle(['10']);

  const step = groverOperator(oracle);
  const sameStep = groverOperator(oracle, start);

  assert.equal(optimalNumIterations(1, 2), 1);
  assert.equal(optimalNumIterations(1n, 2), 1);
  assert.deepEqual(await getProbabilities(start.compose(step)), { '10': 1 });
  assert.deepEqual(await getProbabilities(start.compose(sameStep)), { '10': 1 });
});

test('an ansatz has 3 layers and reverse_linear ties unless told otherwise', () => {
  const defaults = realAmplitudes(3);

  assert.equal(defaults.toQasm(), realAmplitudes(3, 'reverse_linear', 3).toQasm());
  assert.equal(defaults.parameters.length, 12);
  assert.equal(efficientSu2(3).toQasm(), efficientSu2(3, 'reverse_linear', 3).toQasm());
  assert.equal(efficientSu2(3, 'linear', 1).parameters.length, 12);
});

test('an entanglement says which qubits a layer ties', () => {
  const tieCounts: [Entanglement, string, number][] = [
    ['reverse_linear', 'cx q[2], q[3];', 3],
    ['linear', 'cx q[0], q[1];', 3],
    ['circular', 'cx q[3], q[0];', 4],
    ['full', 'cx q[0], q[1];', 6],
  ];
  for (const [entanglement, firstTie, tieCount] of tieCounts) {
    const ties = realAmplitudes(4, entanglement, 1).toQasm().match(/cx .*;/g);

    assert.equal(ties?.[0], firstTie, entanglement);
    assert.equal(ties?.length, tieCount, entanglement);
  }
});

test('a cost becomes an ansatz of one layer unless told otherwise', () => {
  const cost = SparsePauliOp.fromList([
    ['IZZ', 1],
    ['ZZI', 1],
  ]);

  assert.deepEqual(qaoaAnsatz(cost).parameters, ['beta_0', 'gamma_0']);
  assert.deepEqual(qaoaAnsatz(cost, 2).parameters, ['beta_0', 'beta_1', 'gamma_0', 'gamma_1']);
});

test('numbers are added and multiplied', async () => {
  // a is 3, on qubits 0 and 1, and b is 2, on qubits 2 and 3.
  const numbers = new QuantumCircuit(4);
  numbers.x(0);
  numbers.x(1);
  numbers.x(3);

  const sum = new QuantumCircuit(6).compose(numbers).compose(adder(2));
  const product = new QuantumCircuit(9).compose(numbers).compose(multiplier(2));

  assert.deepEqual(await getProbabilities(sum), { '010111': 1 });
  assert.deepEqual(await getProbabilities(product), { '001101011': 1 });
});

test('a state is prepared, and one that a circuit left is prepared again', async () => {
  const wanted: Complex[] = [
    { re: 0.6, im: 0 },
    { re: 0, im: 0.8 },
  ];

  using state = await getStatevector(prepareState(wanted));
  using sameState = await getStatevector(prepareState(state.amplitudes()));

  for (const [index, { re, im }] of sameState.amplitudes().entries()) {
    assert.ok(Math.abs(re - wanted[index]!.re) < 1e-9);
    assert.ok(Math.abs(im - wanted[index]!.im) < 1e-9);
  }
});

test('what cannot be part of a ready-made circuit is refused by name', () => {
  const measured = new QuantumCircuit(1);
  measured.measureAll();
  const wrong = '3' as never;

  assert.throws(() => qft(wrong), /numQubits must be a whole number from 0, not "3"/);
  assert.throws(() => phaseEstimation(3, wrong), /unitary must be a QuantumCircuit/);
  assert.throws(() => phaseEstimation(1, measured), { kind: 'invalid input' });
  assert.throws(() => groverOracle(wrong), /markedStates must be an array, not "3"/);
  assert.throws(() => groverOracle([3 as never]), /a value of markedStates must be a text/);
  assert.throws(() => groverOperator(measured, null as never), /statePreparation must be a/);
  assert.throws(() => optimalNumIterations(wrong, 2), /numSolutions must be/);
  assert.throws(() => realAmplitudes(2, wrong), /entanglement must be 'reverse_linear', .*"3"/);
  assert.throws(() => efficientSu2(2, 'full', wrong), /reps must be a whole number/);
  assert.throws(() => qaoaAnsatz(wrong), /costOperator must be a SparsePauliOp/);
  assert.throws(() => prepareState([1 as never]), /an amplitude must be a plain object, not 1/);
  assert.throws(() => prepareState([{ re: 1 } as never]), /im of an amplitude must be a number/);
  assert.throws(() => adder(10_001), { kind: 'unsupported' });
});

/** The values the qubits of a circuit may have, each as a key of counts, and how likely it is. */
async function getProbabilities(circuit: QuantumCircuit): Promise<Record<string, number>> {
  using state = await getStatevector(circuit);
  const probabilities: Record<string, number> = {};
  for (const [value, probability] of state.probabilitiesDict()) {
    const rounded = Number(probability.toFixed(9));
    if (rounded > 0) {
      probabilities[value] = rounded;
    }
  }
  return probabilities;
}
