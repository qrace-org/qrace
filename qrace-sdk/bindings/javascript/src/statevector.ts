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
import {
  checkBigCount,
  checkCount,
  checkCounts,
  checkHandle,
  checkInstance,
  checkOpen,
  checkOptions,
  checkText,
} from './arguments.js';
import { QuantumCircuit } from './circuit.js';
import { type Counts, readCounts } from './counts.js';
import { AlqontrolError } from './errors.js';
import { native } from './native.js';
import { SparsePauliOp } from './observables.js';

/** The most qubits a state may have to be given as an object for each value: about a million. */
const MAX_LISTED_QUBITS = 20;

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
    this.#handle = checkHandle(handle, native.AlqStatevector, 'Statevector', 'getStatevector');
  }

  /** @internal */
  get handle(): AlqStatevector {
    return checkOpen(this.#handle, 'state');
  }

  /** @internal */
  static fromHandle(handle: AlqStatevector): Statevector {
    return new Statevector(handle);
  }

  /**
   * A state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of a 1,
   * and `r` and `l` for those with an `s` after the `h`.
   */
  static fromLabel(label: string): Statevector {
    return new Statevector(native.statevectorFromLabel(checkText(label, 'label')));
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
    return native.statevectorGetProbabilities(this.handle);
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

  /**
   * The state that a circuit leaves of this one, which stays as it is. The circuit is on as many
   * qubits, and neither measures nor resets one.
   */
  async evolve(circuit: QuantumCircuit): Promise<Statevector> {
    using copy = checkInstance(circuit, QuantumCircuit, 'circuit').copy();
    return new Statevector(await native.statevectorEvolve(this.handle, copy.handle));
  }

  /**
   * Measures every qubit of `shots` copies of the state, and counts what they were. The same seed
   * gives the same counts.
   */
  async sampleCounts(
    shots: number | bigint,
    options: { seed?: number | bigint } = {},
  ): Promise<Counts> {
    const count = checkBigCount(shots, 'shots');
    using counts = await native.statevectorSampleCounts(this.handle, count, getSeed(options));
    return readCounts(counts);
  }

  /**
   * Measures some qubits, or every one if none is named, and gives what they were and the state
   * after that. This one stays as it is.
   *
   * The value is written as a key of counts is: the first of `qubits` last.
   */
  async measure(
    qubits: readonly number[] = [],
    options: { seed?: number | bigint } = {},
  ): Promise<{ value: string; state: Statevector }> {
    const places = checkCounts(qubits, 'qubits', 'a qubit to measure');
    using measured = await native.statevectorMeasure(this.handle, places, getSeed(options));
    const state = new Statevector(native.measuredStateGetStatevector(measured));
    return { value: native.measuredStateGetValue(measured)!, state };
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

function getSeed(options: { seed?: number | bigint }): bigint | null {
  checkOptions(options, 'options', ['seed']);
  return options.seed === undefined ? null : checkBigCount(options.seed, 'seed');
}
