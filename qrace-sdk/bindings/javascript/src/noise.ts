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

import type { AlqNoiseModel } from '../generated/alqontrol/index.js';
import { native } from './native.js';

/** What goes wrong with the qubits, and how often. A chance is from 0 to 1, and 0 if left out. */
export interface NoiseModel {
  /** The chance that a gate flips a qubit it is on: an X after it. */
  bitFlip?: number;
  /** The chance that a gate flips the phase of a qubit it is on: a Z after it. */
  phaseFlip?: number;
  /** The chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely. */
  depolarizing?: number;
  /** The same chance for a gate on two qubits or more, for each of its qubits. */
  depolarizingTwoQubit?: number;
  /** The chance that a qubit at 0 is read as 1. */
  readout0As1?: number;
  /** The chance that a qubit at 1 is read as 0. */
  readout1As0?: number;
  /** How a qubit loses its state as time passes. */
  relaxation?: Relaxation;
}

/** How a qubit loses its state as time passes, in seconds. */
export interface Relaxation {
  /** How long a qubit at 1 takes to fall to 0. */
  t1: number;
  /** How long the phase between 0 and 1 takes to fade: at most twice `t1`. */
  t2: number;
  /** How long a gate lasts. */
  gateSeconds: number;
}

/**
 * Copies a noise model into the library, for the caller to close.
 *
 * @internal
 */
export function writeNoise(noise: NoiseModel): AlqNoiseModel {
  const handle = native.noiseModelNew();
  native.noiseModelSetBitFlip(handle, noise.bitFlip ?? 0);
  native.noiseModelSetPhaseFlip(handle, noise.phaseFlip ?? 0);
  native.noiseModelSetDepolarizing(handle, noise.depolarizing ?? 0);
  native.noiseModelSetDepolarizingTwoQubit(handle, noise.depolarizingTwoQubit ?? 0);
  native.noiseModelSetReadout0As1(handle, noise.readout0As1 ?? 0);
  native.noiseModelSetReadout1As0(handle, noise.readout1As0 ?? 0);
  if (noise.relaxation !== undefined) {
    const { t1, t2, gateSeconds } = noise.relaxation;
    native.noiseModelSetRelaxation(handle, t1, t2, gateSeconds);
  }
  return handle;
}
