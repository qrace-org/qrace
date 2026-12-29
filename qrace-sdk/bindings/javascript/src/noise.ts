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

import type { QraceNoiseModel } from '../generated/qrace/index.js';
import { checkCounts, checkList, checkNumber, checkOptions, checkText } from './arguments.js';
import { native } from './native.js';

/** The names `NoiseModel` has. */
const NOISE_NAMES = [
  'bitFlip',
  'phaseFlip',
  'depolarizing',
  'depolarizingTwoQubit',
  'depolarizingPair',
  'readout0As1',
  'readout1As0',
  'relaxation',
  'local',
];
/** The names `Relaxation` has. */
const RELAXATION_NAMES = ['t1', 't2', 'gateSeconds'];
/** The names `LocalNoise` has. */
const LOCAL_NAMES = ['gate', 'qubits', 'noise'];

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
  /** The chance that a gate on two qubits is followed by an error on the pair, each of the 15 as likely. */
  depolarizingPair?: number;
  /** The chance that a qubit at 0 is read as 1. */
  readout0As1?: number;
  /** The chance that a qubit at 1 is read as 0. */
  readout1As0?: number;
  /** How a qubit loses its state as time passes. */
  relaxation?: Relaxation;
  /** The gates and qubits with noise of their own. Of several that fit, the last counts. */
  local?: readonly LocalNoise[];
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

/** The noise of some gates or qubits, in place of that of the model it is in. */
export interface LocalNoise {
  /**
   * The name of the gates it is for, such as `cx`: every gate if left out, and qubits that wait or are
   * read.
   */
  gate?: string;
  /** None for every qubit, one for that qubit, and several for the gates on exactly those. */
  qubits?: readonly number[];
  /** What goes wrong with them. It has no `local` of its own. */
  noise: NoiseModel;
}

/**
 * Copies a noise model into the library, for the caller to close.
 *
 * @internal
 */
export function writeNoise(noise: NoiseModel): QraceNoiseModel {
  checkOptions(noise, 'noise', NOISE_NAMES);
  const handle = native.noiseModelNew();
  native.noiseModelSetBitFlip(handle, getChance(noise, 'bitFlip'));
  native.noiseModelSetPhaseFlip(handle, getChance(noise, 'phaseFlip'));
  native.noiseModelSetDepolarizing(handle, getChance(noise, 'depolarizing'));
  native.noiseModelSetDepolarizingTwoQubit(handle, getChance(noise, 'depolarizingTwoQubit'));
  native.noiseModelSetDepolarizingPair(handle, getChance(noise, 'depolarizingPair'));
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
  for (const local of checkList(noise.local ?? [], 'noise.local')) {
    addLocal(handle, local as LocalNoise);
  }
  return handle;
}

function addLocal(handle: QraceNoiseModel, local: LocalNoise): void {
  checkOptions(local, 'noise.local', LOCAL_NAMES);
  const gate = local.gate === undefined ? null : checkText(local.gate, 'noise.local.gate');
  const qubits = checkCounts(local.qubits ?? [], 'noise.local.qubits', 'a qubit with noise');
  using noise = writeNoise(local.noise);
  native.noiseModelAddLocal(handle, gate, qubits, noise);
}

type ChanceName = Exclude<keyof NoiseModel, 'relaxation' | 'local'>;

/** A chance of the model, or 0 if it is left out. */
function getChance(noise: NoiseModel, name: ChanceName): number {
  const chance = noise[name];
  return chance === undefined ? 0 : checkNumber(chance, `noise.${name}`);
}
