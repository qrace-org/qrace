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

import type { QraceSparsePauliOp } from '../generated/qrace/index.js';
import {
  checkHandle,
  checkInstance,
  checkList,
  checkNumber,
  checkOpen,
  checkText,
} from './arguments.js';
import { QuantumCircuit } from './circuit.js';
import { writeCounts } from './counts.js';
import { native } from './native.js';
import { type SimulationOptions, writeOptions } from './simulation.js';

/** A sum of Pauli strings, each times a number: what is asked of a state or of counts. */
export class SparsePauliOp {
  readonly #handle: QraceSparsePauliOp;

  private constructor(handle: QraceSparsePauliOp) {
    const origin = 'SparsePauliOp.fromList';
    this.#handle = checkHandle(handle, native.QraceSparsePauliOp, 'SparsePauliOp', origin);
  }

  /** @internal */
  get handle(): QraceSparsePauliOp {
    return checkOpen(this.#handle, 'observable');
  }

  /**
   * The sum of Pauli strings, each with the number it is multiplied by:
   * `SparsePauliOp.fromList([['ZZ', 1], ['XX', 0.5]])`.
   *
   * A string has a letter a qubit, `I`, `X`, `Y` or `Z`, and qubit 0 is the last.
   */
  static fromList(list: readonly (readonly [label: string, coefficient: number])[]): SparsePauliOp {
    const labels: string[] = [];
    const coefficients: number[] = [];
    for (const term of checkList(list, 'list')) {
      const [label, coefficient] = checkList(term, 'a term of list');
      labels.push(checkText(label, 'the Pauli string of a term'));
      coefficients.push(checkNumber(coefficient, `the coefficient of '${label}'`));
    }
    return new SparsePauliOp(native.sparsePauliOpFromList(labels, coefficients));
  }

  /** How many qubits the observable is on. */
  get numQubits(): number {
    return native.sparsePauliOpNumQubits(this.handle);
  }

  /** The Pauli strings with their numbers, as `fromList` takes them. */
  toList(): [label: string, coefficient: number][] {
    const list: [string, number][] = [];
    const termCount = native.sparsePauliOpGetTermCount(this.handle);
    for (let index = 0; index < termCount; index++) {
      const term = native.sparsePauliOpGetTerm(this.handle, index);
      list.push([term.label!, term.coefficient]);
    }
    return list;
  }

  /** Gives the memory of the observable back now. */
  close(): void {
    this.#handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
  }
}

/**
 * What an observable is expected to measure of the state a circuit leaves: its mean over many
 * shots, exactly.
 *
 * The circuit neither measures nor resets, and uses 28 qubits at most, or 10,000 if its gates are
 * Clifford gates alone, as `h`, `s` and `cx` are.
 */
export async function getExpectationValue(
  circuit: QuantumCircuit,
  observable: SparsePauliOp,
): Promise<number> {
  using copy = checkInstance(circuit, QuantumCircuit, 'circuit').copy();
  const terms = checkInstance(observable, SparsePauliOp, 'observable').handle;
  using copyOfTerms = native.sparsePauliOpCopy(terms);
  return await native.getExpectationValue(copy.handle, copyOfTerms);
}

/**
 * What an observable is expected to measure on noisy qubits: the mean of what the state of each
 * shot is expected to, which is as close as the shots are many.
 *
 * The circuit may measure and reset as it goes, and what it leaves is then the state after that.
 */
export async function estimateExpectationValue(
  circuit: QuantumCircuit,
  observable: SparsePauliOp,
  options: SimulationOptions = {},
): Promise<number> {
  using copy = checkInstance(circuit, QuantumCircuit, 'circuit').copy();
  const terms = checkInstance(observable, SparsePauliOp, 'observable').handle;
  using copyOfTerms = native.sparsePauliOpCopy(terms);
  using handle = writeOptions(options);
  return await native.estimateExpectationValue(copy.handle, copyOfTerms, handle);
}

/**
 * The mean of an observable over the shots that were counted. The observable is of `I` and `Z`
 * only: a count says nothing of an X or a Y.
 */
export function getExpectationValueOfCounts(
  counts: ReadonlyMap<string, number | bigint>,
  observable: SparsePauliOp,
): number {
  const terms = checkInstance(observable, SparsePauliOp, 'observable').handle;
  using handle = writeCounts(counts);
  return native.getExpectationValueOfCounts(handle, terms);
}
