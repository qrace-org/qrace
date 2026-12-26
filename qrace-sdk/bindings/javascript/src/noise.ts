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
import { checkNumber, checkOptions } from './arguments.js';
import { native } from './native.js';

/** The names `NoiseModel` has. */
const NOISE_NAMES = [
  'bitFlip',
  'phaseFlip',
  'depolarizing',
  'depolarizingTwoQubit',
  'readout0As1',
  'readout1As0',
  'relaxation',
];
/** The names `Relaxation` has. */
const RELAXATION_NAMES = ['t1', 't2', 'gateSeconds'];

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
  checkOptions(noise, 'noise', NOISE_NAMES);
  const handle = native.noiseModelNew();
  native.noiseModelSetBitFlip(handle, getChance(noise, 'bitFlip'));
  native.noiseModelSetPhaseFlip(handle, getChance(noise, 'phaseFlip'));
  native.noiseModelSetDepolarizing(handle, getChance(noise, 'depolarizing'));
  native.noiseModelSetDepolarizingTwoQubit(handle, getChance(noise, 'depolarizingTwoQubit'));
  native.noiseModelSetReadout0As1(handle, getChance(noise, 'readout0As1'));
  native.noiseModelSetReadout1As0(handle, getChance(noise, 'readout1As0'));
  if (noise.relaxation !== undefined) {
    const { relaxation } = noise;
    checkOptions(relaxation, 'noise.relaxation', RELAXATION_NAMES);
    native.noiseModelSetRelaxation(
      handle,
      checkNumber(relaxation.t1, 'noise.relaxation.t1'),
      checkNumber(relaxation.t2, 'noise.relaxation.t2'),
      checkNumber(relaxation.gateSeconds, 'noise.relaxation.gateSeconds'),
    );
  }
  return handle;
}

/** A chance of the model, or 0 if it is left out. */
function getChance(noise: NoiseModel, name: Exclude<keyof NoiseModel, 'relaxation'>): number {
  const chance = noise[name];
  return chance === undefined ? 0 : checkNumber(chance, `noise.${name}`);
}
