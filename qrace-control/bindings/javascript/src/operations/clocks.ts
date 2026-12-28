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

/** Operations on the clocks of a schedule: their phases and frequencies. */

import { native } from '../native.js';
import { Operation } from '../schedule.js';
import { make, splitNamed } from './common.js';

export interface ShiftClockPhase {
  readonly phaseShift: number;
  readonly clock: string;
}

const SHIFT_CLOCK_PHASE_NAMES = [
  'phaseShift',
  'clock',
] satisfies readonly (keyof ShiftClockPhase)[];

/** Shifts the phase of a clock. */
export function shiftClockPhase(options: ShiftClockPhase): Operation {
  return make(options, 'shiftClockPhase', SHIFT_CLOCK_PHASE_NAMES, ({ phaseShift, clock }) =>
    native.operationShiftClockPhase(phaseShift, clock),
  );
}

export interface SetClockPhase {
  readonly phase: number;
  readonly clock: string;
}

const SET_CLOCK_PHASE_NAMES = ['phase', 'clock'] satisfies readonly (keyof SetClockPhase)[];

/** Sets the phase of a clock. */
export function setClockPhase(options: SetClockPhase): Operation {
  return make(options, 'setClockPhase', SET_CLOCK_PHASE_NAMES, ({ phase, clock }) =>
    native.operationSetClockPhase(phase, clock),
  );
}

export interface ResetClockPhase {
  readonly clock: string;
}

const RESET_CLOCK_PHASE_NAMES = ['clock'] satisfies readonly (keyof ResetClockPhase)[];

/** Sets the phase of a clock to 0. */
export function resetClockPhase(options: ResetClockPhase): Operation {
  return make(options, 'resetClockPhase', RESET_CLOCK_PHASE_NAMES, ({ clock }) =>
    native.operationResetClockPhase(clock),
  );
}

export interface ReadClockPhase {
  readonly clock: string;
  readonly reading: string;
}

const READ_CLOCK_PHASE_NAMES = ['clock', 'reading'] satisfies readonly (keyof ReadClockPhase)[];

/** Keeps the phase of a clock as a reading, by a name. */
export function readClockPhase(options: ReadClockPhase): Operation {
  return make(options, 'readClockPhase', READ_CLOCK_PHASE_NAMES, ({ clock, reading }) =>
    native.operationReadClockPhase(clock, reading),
  );
}

export interface ShiftClockPhaseByReadings {
  readonly clock: string;
  readonly phaseShift: number;
  readonly readings: Readonly<Record<string, number>>;
}

const SHIFT_CLOCK_PHASE_BY_READINGS_NAMES = [
  'clock',
  'phaseShift',
  'readings',
] satisfies readonly (keyof ShiftClockPhaseByReadings)[];

/** Shifts the phase of a clock by `phaseShift` and each named reading times its factor. */
export function shiftClockPhaseByReadings(options: ShiftClockPhaseByReadings): Operation {
  return make(
    options,
    'shiftClockPhaseByReadings',
    SHIFT_CLOCK_PHASE_BY_READINGS_NAMES,
    ({ clock, phaseShift, readings }) =>
      native.operationShiftClockPhaseByReadings(phaseShift, clock, ...splitNamed(readings, 'readings')),
  );
}

export interface SetClockPhaseByReadings {
  readonly clock: string;
  readonly phase: number;
  readonly readings: Readonly<Record<string, number>>;
}

const SET_CLOCK_PHASE_BY_READINGS_NAMES = [
  'clock',
  'phase',
  'readings',
] satisfies readonly (keyof SetClockPhaseByReadings)[];

/** Sets the phase of a clock to `phase` and each named reading times its factor. */
export function setClockPhaseByReadings(options: SetClockPhaseByReadings): Operation {
  return make(
    options,
    'setClockPhaseByReadings',
    SET_CLOCK_PHASE_BY_READINGS_NAMES,
    ({ clock, phase, readings }) =>
      native.operationSetClockPhaseByReadings(phase, clock, ...splitNamed(readings, 'readings')),
  );
}

export interface SetClockFrequency {
  readonly clock: string;
  readonly frequency?: number;
}

const SET_CLOCK_FREQUENCY_NAMES = [
  'clock',
  'frequency',
] satisfies readonly (keyof SetClockFrequency)[];

/** Sets the frequency of a clock: that of the schedule again if left out. */
export function setClockFrequency(options: SetClockFrequency): Operation {
  return make(
    options,
    'setClockFrequency',
    SET_CLOCK_FREQUENCY_NAMES,
    ({ clock, frequency = null }) =>
      native.operationSetClockFrequency(clock, frequency),
  );
}
