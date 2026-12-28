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

import type { AlqSimulationOptions, AlqSimulationResult } from '../generated/alqontrol/index.js';
import {
  checkBigCount,
  checkCount,
  checkHandle,
  checkInstance,
  checkOptions,
} from './arguments.js';
import { QuantumCircuit } from './circuit.js';
import { type Counts, readCounts } from './counts.js';
import { native } from './native.js';
import { type NoiseModel, writeNoise } from './noise.js';

/** The names `SimulationOptions` has. */
const OPTION_NAMES = ['shots', 'seed', 'maxQubits', 'noise'];

/** How a circuit is simulated. */
export interface SimulationOptions {
  /** How many times the circuit is run: 1024 if left out. */
  shots?: number | bigint;
  /**
   * What the random numbers start from: the same seed gives the same counts. A seed
   * past 2^53 is a `bigint`.
   */
  seed?: number | bigint;
  /**
   * The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out,
   * whose state takes 4 GiB.
   */
  maxQubits?: number;
  /** How noisy the qubits are. Without it, gates and measurements are exact. */
  noise?: NoiseModel;
}

/** What a simulation measured. */
export class SimulationResult {
  /** How many times the circuit was run. */
  readonly shots: number;
  /** What the random numbers started from: given again, it gives the same counts again. */
  readonly seed: bigint;
  readonly #counts: Counts;

  private constructor(handle: AlqSimulationResult) {
    checkHandle(handle, native.AlqSimulationResult, 'SimulationResult', 'simulate');
    using counts = native.simulationResultGetCounts(handle);
    this.#counts = readCounts(counts);
    this.shots = Number(native.simulationResultGetShots(handle));
    this.seed = native.simulationResultGetSeed(handle);
  }

  /** @internal */
  static fromHandle(handle: AlqSimulationResult): SimulationResult {
    return new SimulationResult(handle);
  }

  /** How many shots measured each value of the bits, in a `Map` of the caller's own. */
  getCounts(): Counts {
    return new Map(this.#counts);
  }
}

/**
 * Runs a circuit `shots` times and counts what its bits were at the end of each. The circuit is
 * run as it is now: what is added to it before the promise is kept changes nothing.
 */
export async function simulate(
  circuit: QuantumCircuit,
  options: SimulationOptions = {},
): Promise<SimulationResult> {
  using copy = checkInstance(circuit, QuantumCircuit, 'circuit').copy();
  using handle = writeOptions(options);
  using result = await native.simulate(copy.handle, handle);
  return SimulationResult.fromHandle(result);
}

/**
 * Copies options into the library, for the caller to close.
 *
 * @internal
 */
export function writeOptions(options: SimulationOptions): AlqSimulationOptions {
  checkOptions(options, 'options', OPTION_NAMES);
  const handle = native.simulationOptionsNew();
  if (options.shots !== undefined) {
    native.simulationOptionsSetShots(handle, checkBigCount(options.shots, 'shots'));
  }
  if (options.seed !== undefined) {
    native.simulationOptionsSetSeed(handle, checkBigCount(options.seed, 'seed'));
  }
  if (options.maxQubits !== undefined) {
    native.simulationOptionsSetMaxQubits(handle, checkCount(options.maxQubits, 'maxQubits'));
  }
  if (options.noise !== undefined) {
    using noise = writeNoise(options.noise);
    native.simulationOptionsSetNoise(handle, noise);
  }
  return handle;
}
