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

/** Ready-made circuits: the parts that quantum algorithms are put together from. */

import type { QraceComplex, QraceEntanglement } from '../generated/qrace/index.js';
import {
  checkBigCount,
  checkCount,
  checkInstance,
  checkList,
  checkNumber,
  checkOptions,
  checkText,
  describe,
  refuse,
} from './arguments.js';
import { QuantumCircuit } from './circuit.js';
import { native } from './native.js';
import { SparsePauliOp } from './observables.js';
import type { Complex } from './statevector.js';

/** How many layers an ansatz for VQE has unless told otherwise, as in Qiskit. */
const DEFAULT_REPS = 3;

/**
 * Which qubits a layer of an ansatz ties together: each with the next, the last pair first
 * (`'reverse_linear'`) or the first pair first (`'linear'`), the last with the first too
 * (`'circular'`), or each with every one after it (`'full'`).
 */
export type Entanglement = 'reverse_linear' | 'linear' | 'circular' | 'full';

/** The quantum Fourier transform. Its `inverse()` undoes it. */
export function qft(numQubits: number): QuantumCircuit {
  return new QuantumCircuit(native.qft(checkCount(numQubits, 'numQubits')));
}

/**
 * How far `unitary` turns the phase of a state. The first `numEvaluationQubits` qubits are
 * measured afterwards: the number they make, of `2 ** numEvaluationQubits`, is the part of a
 * whole turn. The qubits of `unitary` follow them.
 */
export function phaseEstimation(
  numEvaluationQubits: number,
  unitary: QuantumCircuit,
): QuantumCircuit {
  const count = checkCount(numEvaluationQubits, 'numEvaluationQubits');
  const turn = checkInstance(unitary, QuantumCircuit, 'unitary').handle;
  return new QuantumCircuit(native.phaseEstimation(count, turn));
}

/**
 * What marks the values a search looks for, each written as a key of counts is, qubit 0 last:
 * `groverOracle(['011'])`.
 */
export function groverOracle(markedStates: readonly string[]): QuantumCircuit {
  const states = Array.from(checkList(markedStates, 'markedStates'), readState);
  return new QuantumCircuit(native.groverOracle(states));
}

/**
 * One step of Grover's search. The search starts from what `statePreparation` makes of qubits at
 * 0, or from every value alike if it is left out.
 */
export function groverOperator(
  oracle: QuantumCircuit,
  statePreparation?: QuantumCircuit,
): QuantumCircuit {
  const marks = checkInstance(oracle, QuantumCircuit, 'oracle').handle;
  const start =
    statePreparation === undefined
      ? null
      : checkInstance(statePreparation, QuantumCircuit, 'statePreparation').handle;
  return new QuantumCircuit(native.groverOperator(marks, start));
}

/**
 * How many steps of a search make a marked value most likely, where `numSolutions` of the values
 * of `numQubits` qubits are marked and the search starts from every value alike.
 */
export function optimalNumIterations(numSolutions: number | bigint, numQubits: number): number {
  return native.optimalNumIterations(
    checkBigCount(numSolutions, 'numSolutions'),
    checkCount(numQubits, 'numQubits'),
  );
}

/**
 * An ansatz for VQE, of real amplitudes: `ry` on each qubit, `reps` times followed by a layer of
 * `cx` and `ry` again. Its parameters are `theta_0` and on.
 */
export function realAmplitudes(
  numQubits: number,
  entanglement: Entanglement = 'reverse_linear',
  reps = DEFAULT_REPS,
): QuantumCircuit {
  const count = checkCount(numQubits, 'numQubits');
  const ties = getEntanglement(entanglement);
  return new QuantumCircuit(native.realAmplitudes(count, ties, checkCount(reps, 'reps')));
}

/** An ansatz as `realAmplitudes`, with an `rz` on each qubit after each layer of `ry`. */
export function efficientSu2(
  numQubits: number,
  entanglement: Entanglement = 'reverse_linear',
  reps = DEFAULT_REPS,
): QuantumCircuit {
  const count = checkCount(numQubits, 'numQubits');
  const ties = getEntanglement(entanglement);
  return new QuantumCircuit(native.efficientSu2(count, ties, checkCount(reps, 'reps')));
}

/**
 * The ansatz of QAOA for a cost to make the least. Its parameters are `beta_0` and on, and then
 * `gamma_0` and on, `reps` of each.
 */
export function qaoaAnsatz(costOperator: SparsePauliOp, reps = 1): QuantumCircuit {
  const cost = checkInstance(costOperator, SparsePauliOp, 'costOperator').handle;
  return new QuantumCircuit(native.qaoaAnsatz(cost, checkCount(reps, 'reps')));
}

/**
 * The sum of two numbers: `b` becomes `a + b`. The registers are `a` and `b`, of `numStateQubits`
 * each, `carry` and `helper`, of one each.
 */
export function adder(numStateQubits: number): QuantumCircuit {
  return new QuantumCircuit(native.adder(checkCount(numStateQubits, 'numStateQubits')));
}

/**
 * The product of two numbers: `product` becomes `a * b`. The registers are `a` and `b`, of
 * `numStateQubits` each, `product`, twice as long, and `helper`, of one.
 */
export function multiplier(numStateQubits: number): QuantumCircuit {
  return new QuantumCircuit(native.multiplier(checkCount(numStateQubits, 'numStateQubits')));
}

/**
 * A given state, made of qubits at 0: `prepareState([{ re: 0.6, im: 0 }, { re: 0, im: 0.8 }])`.
 * It has an amplitude for each value of the qubits, as `Statevector.amplitudes` gives them.
 */
export function prepareState(amplitudes: readonly Complex[]): QuantumCircuit {
  const state = Array.from(checkList(amplitudes, 'amplitudes'), readAmplitude);
  return new QuantumCircuit(native.prepareState(state));
}

function readState(state: unknown): string {
  return checkText(state, 'a value of markedStates');
}

function readAmplitude(amplitude: unknown): QraceComplex {
  checkOptions(amplitude, 'an amplitude', ['re', 'im']);
  const { re, im } = amplitude as Complex;
  return {
    re: checkNumber(re, 're of an amplitude'),
    im: checkNumber(im, 'im of an amplitude'),
  };
}

function getEntanglement(entanglement: Entanglement): QraceEntanglement {
  switch (entanglement) {
    case 'reverse_linear':
      return native.QraceEntanglement.REVERSE_LINEAR;
    case 'linear':
      return native.QraceEntanglement.LINEAR;
    case 'circular':
      return native.QraceEntanglement.CIRCULAR;
    case 'full':
      return native.QraceEntanglement.FULL;
    default: {
      const wanted = "'reverse_linear', 'linear', 'circular' or 'full'";
      throw refuse(`entanglement must be ${wanted}, not ${describe(entanglement)}`);
    }
  }
}
