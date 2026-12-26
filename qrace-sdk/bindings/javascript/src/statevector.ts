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

import type { AlqStatevector } from '../generated/alqontrol/index.js';
import { checkCount, checkInstance, checkOpen } from './arguments.js';
import { QuantumCircuit } from './circuit.js';
import { AlqontrolError } from './errors.js';
import { native } from './native.js';
import { SparsePauliOp } from './observables.js';

/** The most qubits a state may have to be given as an object for each value: about a million. */
const MAX_LISTED_QUBITS = 20;
/** How many probabilities are copied from the library at once. */
const PART_SIZE = 2 ** 20;

/** A complex number: its real and its imaginary part. */
export interface Complex {
  re: number;
  im: number;
}

/**
 * The state a circuit that neither measures nor resets leaves, with exact gates: 28 qubits at
 * most.
 */
export async function getStatevector(circuit: QuantumCircuit): Promise<Statevector> {
  using copy = checkInstance(circuit, QuantumCircuit, 'circuit').copy();
  return Statevector.fromHandle(await native.getStatevector(copy.handle));
}

/**
 * The state of some qubits. Its memory is given back when it is closed, or some time after
 * nothing uses it any more.
 */
export class Statevector {
  readonly #handle: AlqStatevector;

  private constructor(handle: AlqStatevector) {
    this.#handle = handle;
  }

  /** @internal */
  get handle(): AlqStatevector {
    return checkOpen(this.#handle, 'state');
  }

  /** @internal */
  static fromHandle(handle: AlqStatevector): Statevector {
    return new Statevector(handle);
  }

  /** How many qubits the state is of. */
  get numQubits(): number {
    return native.statevectorNumQubits(this.handle);
  }

  /**
   * The amplitude of each value of the qubits, at the index the value is as a number: bit `q`
   * of the index is qubit `q`. For a state of 20 qubits at most.
   */
  amplitudes(): Complex[] {
    this.#checkListed('amplitudes');
    return native.statevectorGetAmplitudes(this.handle);
  }

  /** One amplitude: the one at `index` of `amplitudes`, for a state of any size. */
  amplitude(index: number): Complex {
    return native.statevectorGetAmplitude(this.handle, checkCount(index, 'index'));
  }

  /** How likely each value of the qubits is to be measured, at the index its amplitude has. */
  probabilities(): Float64Array {
    const probabilities = new Float64Array(2 ** this.numQubits);
    for (let first = 0; first < probabilities.length; first += PART_SIZE) {
      const end = Math.min(first + PART_SIZE, probabilities.length);
      const part = native.statevectorGetProbabilitiesBetween(this.handle, first, end);
      probabilities.set(part, first);
    }
    return probabilities;
  }

  /**
   * How likely each value of the qubits is to be measured, by the value as a key of counts
   * writes it: qubit 0 last. A value that is never measured is left out. For a state of 20 qubits
   * at most.
   */
  probabilitiesDict(): Map<string, number> {
    this.#checkListed('probabilitiesDict');
    const numQubits = this.numQubits;
    const probabilities = new Map<string, number>();
    for (const [index, probability] of this.probabilities().entries()) {
      if (probability > 0) {
        probabilities.set(index.toString(2).padStart(numQubits, '0'), probability);
      }
    }
    return probabilities;
  }

  /** What the state is expected to measure of an observable: its mean over many shots. */
  expectationValue(observable: SparsePauliOp): number {
    const terms = checkInstance(observable, SparsePauliOp, 'observable').handle;
    return native.statevectorExpectationValue(this.handle, terms);
  }

  /** Refuses a state whose values, each as an object, would not fit in Node's memory. */
  #checkListed(method: string): void {
    const numQubits = this.numQubits;
    if (numQubits > MAX_LISTED_QUBITS) {
      const message =
        `unsupported: ${method}() is for ${MAX_LISTED_QUBITS} qubits at most, and the state has ` +
        `${numQubits}: use probabilities(), or amplitude(index) for one`;
      throw new AlqontrolError(message, 'unsupported');
    }
  }

  /** Gives the memory of the state back now. */
  close(): void {
    this.#handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
  }
}
