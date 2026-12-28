// This code is part of rfqontrol.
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

/** Pulses: what an output plays. */

import { checkList } from '../arguments.js';
import { native } from '../native.js';
import type { Complex } from '../results.js';
import { Operation } from '../schedule.js';
import { findOptional, make, toComplex } from './common.js';

/** The names of each enum, in the order of the numbers the C ABI has for them, from 1. */
const INTERPOLATIONS = ['linear', 'nearest', 'zero', 'slinear', 'quadratic', 'cubic'] as const;

/** How the values between the samples of a `numericalPulse` are found. */
export type Interpolation = (typeof INTERPOLATIONS)[number];

export interface IdlePulse {
  readonly duration: number;
}

const IDLE_PULSE_NAMES = ['duration'] satisfies readonly (keyof IdlePulse)[];

/** Nothing, for a time. */
export function idlePulse(options: IdlePulse): Operation {
  return make(options, 'idlePulse', IDLE_PULSE_NAMES, ({ duration }) =>
    native.operationIdlePulse(duration),
  );
}

export interface SquarePulse {
  readonly amplitude: number | Complex;
  readonly duration: number;
  readonly port: string;
  readonly clock?: string;
  readonly phase?: number;
}

const SQUARE_PULSE_NAMES = [
  'amplitude',
  'duration',
  'port',
  'clock',
  'phase',
] satisfies readonly (keyof SquarePulse)[];

/** A pulse of one amplitude. */
export function squarePulse(options: SquarePulse): Operation {
  return make(
    options,
    'squarePulse',
    SQUARE_PULSE_NAMES,
    ({ amplitude, duration, port, clock = null, phase = 0 }) =>
      native.operationSquarePulse(toComplex(amplitude), duration, port, clock, phase),
  );
}

export interface DragPulse {
  readonly amplitude: number;
  readonly beta: number;
  readonly duration: number;
  readonly port: string;
  readonly clock: string;
  readonly sigma?: number;
  readonly phase?: number;
}

const DRAG_PULSE_NAMES = [
  'amplitude',
  'beta',
  'duration',
  'port',
  'clock',
  'sigma',
  'phase',
] satisfies readonly (keyof DragPulse)[];

/** A Gaussian with its derivative on the other quadrature, `beta` of it. */
export function dragPulse(options: DragPulse): Operation {
  return make(
    options,
    'dragPulse',
    DRAG_PULSE_NAMES,
    ({ amplitude, beta, duration, port, clock, sigma = null, phase = 0 }) =>
      native.operationDragPulse(amplitude, beta, duration, port, clock, sigma, phase),
  );
}

export interface GaussPulse {
  readonly amplitude: number;
  readonly duration: number;
  readonly port: string;
  readonly clock?: string;
  readonly sigma?: number;
  readonly phase?: number;
}

const GAUSS_PULSE_NAMES = [
  'amplitude',
  'duration',
  'port',
  'clock',
  'sigma',
  'phase',
] satisfies readonly (keyof GaussPulse)[];

/** A Gaussian pulse. */
export function gaussPulse(options: GaussPulse): Operation {
  return make(
    options,
    'gaussPulse',
    GAUSS_PULSE_NAMES,
    ({ amplitude, duration, port, clock = null, sigma = null, phase = 0 }) =>
      native.operationGaussPulse(amplitude, duration, port, clock, sigma, phase),
  );
}

export interface RampPulse {
  readonly amplitude: number;
  readonly duration: number;
  readonly port: string;
  readonly clock?: string;
  readonly phase?: number;
}

const RAMP_PULSE_NAMES = [
  'amplitude',
  'duration',
  'port',
  'clock',
  'phase',
] satisfies readonly (keyof RampPulse)[];

/** A pulse that rises from 0 to its amplitude. */
export function rampPulse(options: RampPulse): Operation {
  return make(
    options,
    'rampPulse',
    RAMP_PULSE_NAMES,
    ({ amplitude, duration, port, clock = null, phase = 0 }) =>
      native.operationRampPulse(amplitude, duration, port, clock, phase),
  );
}

export interface SoftSquarePulse {
  readonly amplitude: number;
  readonly duration: number;
  readonly port: string;
  readonly clock?: string;
  readonly phase?: number;
}

const SOFT_SQUARE_PULSE_NAMES = [
  'amplitude',
  'duration',
  'port',
  'clock',
  'phase',
] satisfies readonly (keyof SoftSquarePulse)[];

/** A square pulse with smoothed edges. */
export function softSquarePulse(options: SoftSquarePulse): Operation {
  return make(
    options,
    'softSquarePulse',
    SOFT_SQUARE_PULSE_NAMES,
    ({ amplitude, duration, port, clock = null, phase = 0 }) =>
      native.operationSoftSquarePulse(amplitude, duration, port, clock, phase),
  );
}

export interface NumericalPulse {
  readonly samples: readonly (number | Complex)[];
  readonly tSamples: readonly number[];
  readonly port: string;
  readonly clock?: string;
  readonly amplitude?: number | Complex;
  readonly interpolation?: Interpolation;
  readonly phase?: number;
}

const NUMERICAL_PULSE_NAMES = [
  'samples',
  'tSamples',
  'port',
  'clock',
  'amplitude',
  'interpolation',
  'phase',
] satisfies readonly (keyof NumericalPulse)[];

/** A pulse of samples at the times `tSamples`, with what is between them interpolated. */
export function numericalPulse(options: NumericalPulse): Operation {
  return make(
    options,
    'numericalPulse',
    NUMERICAL_PULSE_NAMES,
    ({ samples, tSamples, port, clock = null, amplitude = 1, interpolation, phase = 0 }) =>
      native.operationNumericalPulse(
        checkList(samples, 'samples').map((sample) => toComplex(sample as number | Complex)),
        [...tSamples],
        port,
        clock,
        toComplex(amplitude),
        findOptional(INTERPOLATIONS, interpolation, 'an interpolation'),
        phase,
      ),
  );
}

export interface VoltageOffset {
  readonly offsetPathI: number;
  readonly offsetPathQ: number;
  readonly port: string;
  readonly clock?: string;
}

const VOLTAGE_OFFSET_NAMES = [
  'offsetPathI',
  'offsetPathQ',
  'port',
  'clock',
] satisfies readonly (keyof VoltageOffset)[];

/** An offset on each path of a port, kept until another is set. */
export function voltageOffset(options: VoltageOffset): Operation {
  return make(
    options,
    'voltageOffset',
    VOLTAGE_OFFSET_NAMES,
    ({ offsetPathI, offsetPathQ, port, clock = null }) =>
      native.operationVoltageOffset(offsetPathI, offsetPathQ, port, clock),
  );
}

export interface MarkerPulse {
  readonly duration: number;
  readonly port: string;
  readonly clock?: string;
  readonly fineStartDelay?: number;
  readonly fineEndDelay?: number;
}

const MARKER_PULSE_NAMES = [
  'duration',
  'port',
  'clock',
  'fineStartDelay',
  'fineEndDelay',
] satisfies readonly (keyof MarkerPulse)[];

/** A digital output held high. */
export function markerPulse(options: MarkerPulse): Operation {
  return make(
    options,
    'markerPulse',
    MARKER_PULSE_NAMES,
    ({ duration, port, clock = null, fineStartDelay = 0, fineEndDelay = 0 }) =>
      native.operationMarkerPulse(duration, port, clock, fineStartDelay, fineEndDelay),
  );
}
