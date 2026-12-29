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

/** Gates on qubits, which the device configuration says how to play. */

import type { QraceControlDeviceOverride, QraceControlGate } from '../../generated/qrace_control/index.js';
import { checkPlainObject, refuse } from '../arguments.js';
import { native } from '../native.js';
import { Operation } from '../schedule.js';
import { make } from './common.js';

/** What a gate is played with on this occasion, in place of what the device configuration says. */
export type DeviceOverrides = Readonly<Record<string, number | string | boolean>>;

/** A gate on one qubit. */
export interface OneQubitGate {
  readonly qubit: string;
  readonly deviceOverrides?: DeviceOverrides;
}

/** A gate on each of some qubits. */
export interface QubitsGate {
  readonly qubits: readonly string[];
  readonly deviceOverrides?: DeviceOverrides;
}

/** A gate of a control on a target. */
export interface TwoQubitGate {
  readonly control: string;
  readonly target: string;
  readonly deviceOverrides?: DeviceOverrides;
}

/** What the gates of one kind share: the names of their options, and where their qubits are. */
interface GateKind<T> {
  readonly names: readonly (keyof T)[];
  readonly getQubits: (options: T) => string[];
}

const ONE_QUBIT: GateKind<OneQubitGate> = {
  names: ['qubit', 'deviceOverrides'],
  getQubits: ({ qubit }) => [qubit],
};
const QUBITS: GateKind<QubitsGate> = {
  names: ['qubits', 'deviceOverrides'],
  getQubits: ({ qubits }) => [...qubits],
};
const TWO_QUBIT: GateKind<TwoQubitGate> = {
  names: ['control', 'target', 'deviceOverrides'],
  getQubits: ({ control, target }) => [control, target],
};

/** A turn of half a circle around the X axis. */
export const x = defineGate(native.QraceControlGate.X, 'x', ONE_QUBIT);
/** A turn of half a circle around the Y axis. */
export const y = defineGate(native.QraceControlGate.Y, 'y', ONE_QUBIT);
/** A quarter turn around the X axis. */
export const x90 = defineGate(native.QraceControlGate.X90, 'x90', ONE_QUBIT);
/** A quarter turn around the Y axis. */
export const y90 = defineGate(native.QraceControlGate.Y90, 'y90', ONE_QUBIT);
/** A turn of half a circle around the Z axis. */
export const z = defineGate(native.QraceControlGate.Z, 'z', ONE_QUBIT);
/** A quarter turn around the Z axis. */
export const z90 = defineGate(native.QraceControlGate.Z90, 'z90', ONE_QUBIT);
/** The S gate. */
export const s = defineGate(native.QraceControlGate.S, 's', ONE_QUBIT);
/** The inverse of the S gate. */
export const sDagger = defineGate(native.QraceControlGate.S_DAGGER, 'sDagger', ONE_QUBIT);
/** The T gate. */
export const t = defineGate(native.QraceControlGate.T, 't', ONE_QUBIT);
/** The inverse of the T gate. */
export const tDagger = defineGate(native.QraceControlGate.T_DAGGER, 'tDagger', ONE_QUBIT);
/** A Hadamard gate on each qubit. */
export const h = defineGate(native.QraceControlGate.H, 'h', QUBITS);
/** Puts each qubit in 0. */
export const reset = defineGate(native.QraceControlGate.RESET, 'reset', QUBITS);
/** A controlled Z. */
export const cz = defineGate(native.QraceControlGate.CZ, 'cz', TWO_QUBIT);
/** A controlled NOT. */
export const cnot = defineGate(native.QraceControlGate.CNOT, 'cnot', TWO_QUBIT);

export interface Rxy {
  readonly theta: number;
  readonly phi: number;
  readonly qubit: string;
  readonly deviceOverrides?: DeviceOverrides;
}

const RXY_NAMES = ['theta', 'phi', 'qubit', 'deviceOverrides'] satisfies readonly (keyof Rxy)[];

/** A rotation by `theta` around an axis of the equator at `phi`. */
export function rxy(options: Rxy): Operation {
  return make(options, 'rxy', RXY_NAMES, ({ theta, phi, qubit, deviceOverrides }) =>
    native.operationRxy(theta, phi, qubit, writeOverrides(deviceOverrides)),
  );
}

export interface Rz {
  readonly theta: number;
  readonly qubit: string;
  readonly deviceOverrides?: DeviceOverrides;
}

const RZ_NAMES = ['theta', 'qubit', 'deviceOverrides'] satisfies readonly (keyof Rz)[];

/** A rotation by `theta` around the Z axis. */
export function rz(options: Rz): Operation {
  return make(options, 'rz', RZ_NAMES, ({ theta, qubit, deviceOverrides }) =>
    native.operationRz(theta, qubit, writeOverrides(deviceOverrides)),
  );
}

export interface Measure {
  readonly qubits: readonly string[];
  readonly acqLabel?: string;
  readonly acqProtocol?: string;
  readonly averageSegmentRepetitions?: boolean;
  readonly feedbackTriggerLabel?: string;
  readonly deviceOverrides?: DeviceOverrides;
}

const MEASURE_NAMES = [
  'qubits',
  'acqLabel',
  'acqProtocol',
  'averageSegmentRepetitions',
  'feedbackTriggerLabel',
  'deviceOverrides',
] satisfies readonly (keyof Measure)[];

/** Measures qubits, each into the label `acqLabel` or its own name. */
export function measure(options: Measure): Operation {
  return make(options, 'measure', MEASURE_NAMES, ({
      qubits,
      acqLabel = null,
      acqProtocol = null,
      averageSegmentRepetitions = null,
      feedbackTriggerLabel = null,
      deviceOverrides,
    }) =>
    native.operationMeasure(
      [...qubits],
      acqLabel,
      acqProtocol,
      averageSegmentRepetitions,
      feedbackTriggerLabel,
      writeOverrides(deviceOverrides),
    ),
  );
}

export interface ConditionalReset {
  readonly qubit: string;
  readonly acqLabel?: string;
  readonly averageSegmentRepetitions?: boolean;
}

const CONDITIONAL_RESET_NAMES = [
  'qubit',
  'acqLabel',
  'averageSegmentRepetitions',
] satisfies readonly (keyof ConditionalReset)[];

/** Measures a qubit and flips it if it was 1. */
export function conditionalReset(options: ConditionalReset): Operation {
  return make(
    options,
    'conditionalReset',
    CONDITIONAL_RESET_NAMES,
    ({ qubit, acqLabel = null, averageSegmentRepetitions = null }) =>
      native.operationConditionalReset(qubit, acqLabel, averageSegmentRepetitions),
  );
}


/** The function that makes a gate of a kind out of its options. */
function defineGate<T extends { readonly deviceOverrides?: DeviceOverrides }>(
  gate: QraceControlGate,
  name: string,
  kind: GateKind<T>,
): (options: T) => Operation {
  return (options) =>
    make(options, name, kind.names as readonly string[], (given) =>
      native.operationGate(gate, kind.getQubits(given), writeOverrides(given.deviceOverrides)),
    );
}

/** Each override as the C ABI takes it: a number, a text or a truth value. */
function writeOverrides(overrides: DeviceOverrides = {}): QraceControlDeviceOverride[] {
  const kinds = native.QraceControlOverrideKind;
  return Object.entries(checkPlainObject(overrides, 'deviceOverrides')).map(([name, value]) => {
    switch (typeof value) {
      case 'number':
        return { name, kind: kinds.NUMBER, number: value, flag: false };
      case 'string':
        return { name, kind: kinds.TEXT, number: 0, text: value, flag: false };
      case 'boolean':
        return { name, kind: kinds.FLAG, number: 0, flag: value };
      default:
        throw refuse(`the override '${name}' must be a number, a text or a truth value`);
    }
  });
}
