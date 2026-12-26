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
import type { QuantumCircuit } from './circuit.js';
import { native } from './native.js';
import type { SparsePauliOp } from './observables.js';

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
  using copy = circuit.copy();
  return Statevector.fromHandle(await native.getStatevector(copy.handle));
}

/**
 * The state of some qubits. Its memory is given back when it is closed, or some time after
 * nothing uses it any more.
 */
export class Statevector {
  /** @internal */
  readonly handle: AlqStatevector;

  private constructor(handle: AlqStatevector) {
    this.handle = handle;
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
   * of the index is qubit `q`.
   */
  amplitudes(): Complex[] {
    return native.statevectorGetAmplitudes(this.handle);
  }

  /** How likely each value of the qubits is to be measured, at the index its amplitude has. */
  probabilities(): number[] {
    return native.statevectorGetProbabilities(this.handle);
  }

  /**
   * How likely each value of the qubits is to be measured, by the value as a key of counts
   * writes it: qubit 0 last. A value that is never measured is left out.
   */
  probabilitiesDict(): Map<string, number> {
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
    return native.statevectorExpectationValue(this.handle, observable.handle);
  }

  /** Gives the memory of the state back now. */
  close(): void {
    this.handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
  }
}
