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

/** What one sequencer runs, and what it says and acquires when it has. */

import { readFileSync } from 'node:fs';

import type {
  QraceControlAcquisition,
  QraceControlAcquisitions,
  QraceControlAcquisitionSpec,
  QraceControlSequence,
  QraceControlSequencerReport,
  QraceControlWaveform,
} from '../generated/qrace_control/index.js';
import { callLayer, checkOptions, checkPlainObject, checkText } from './arguments.js';
import { native } from './native.js';

const SEQUENCE_NAMES = ['program', 'waveforms', 'weights', 'acquisitions'];
const WAVEFORM_NAMES = ['data', 'index'];
const ACQUISITION_NAMES = ['numBins', 'index'];
/** Whether a sequencer is well, at the number the C ABI has for it. */
const STATUSES = ['OKAY', 'WARNING', 'ERROR'] as const;
/** What a sequencer is doing, at the number the C ABI has for it. */
const STATES = ['IDLE', 'ARMED', 'RUNNING', 'Q1_STOPPED', 'STOPPED'] as const;

/** Samples a program plays, or integrates an input against. */
export interface Waveform {
  /** Each from -1 to 1. */
  readonly data: readonly number[];
  /** The number the program refers to it by: the cluster picks one if left out. */
  readonly index?: number;
}

/** Room for what a program acquires. */
export interface AcquisitionSpec {
  readonly numBins: number;
  /** The number the program refers to it by: the cluster picks one if left out. */
  readonly index?: number;
}

/** What a sequence is made of. */
export interface SequenceValues {
  /** Q1ASM source. */
  readonly program: string;
  readonly waveforms?: Readonly<Record<string, Waveform>>;
  readonly weights?: Readonly<Record<string, Waveform>>;
  readonly acquisitions?: Readonly<Record<string, AcquisitionSpec>>;
}

/** What one sequencer runs, as in the sequence files of qblox-instruments. */
export class Sequence {
  /** @internal */
  readonly handle: QraceControlSequence;

  /** Makes a sequence of its values, which the library checks. */
  constructor(values: SequenceValues);
  /** @internal */
  constructor(handle: QraceControlSequence);
  constructor(given: SequenceValues | QraceControlSequence) {
    this.handle = given instanceof native.QraceControlSequence ? given : makeSequence(given);
  }

  /**
   * Reads the JSON of a sequence file. An attribute a sequence lacks and a name that is given
   * twice are refused.
   */
  static fromJson(text: string): Sequence {
    return new Sequence(native.sequenceRead(checkText(text, 'text'), native.QraceControlFormat.JSON));
  }

  /** Reads a sequence file. */
  static fromFile(path: string): Sequence {
    return Sequence.fromJson(readFileSync(checkText(path, 'path'), 'utf8'));
  }
}

/** What a sequencer says of itself. */
export interface SequencerStatus {
  readonly status: (typeof STATUSES)[number];
  readonly state: (typeof STATES)[number];
  readonly exitCode: number;
  readonly infoFlags: readonly string[];
  readonly warnFlags: readonly string[];
  readonly errFlags: readonly string[];
  readonly log: string;
}

/** The raw input of one path, each sample from -1 to 1, averaged over `avgCnt` traces. */
export interface ScopePath {
  readonly data: readonly number[];
  readonly isOutOfRange: boolean;
  readonly avgCnt: number;
}

/**
 * One named acquisition of a sequencer: its raw input traces, and one entry for each bin. A bin
 * nothing was acquired into is NaN, with an `avgCnt` of 0.
 */
export interface Acquisition {
  readonly index: number;
  readonly acquisition: {
    readonly scope: { readonly path0: ScopePath; readonly path1: ScopePath };
    readonly bins: {
      /** The integrated input of each path, averaged over the bin's acquisitions. */
      readonly integration: { readonly path0: readonly number[]; readonly path1: readonly number[] };
      readonly threshold: readonly number[];
      readonly avgCnt: readonly number[];
    };
  };
}

/**
 * Copies the status of a sequencer out of the library.
 *
 * @internal
 */
export function readStatus(report: QraceControlSequencerReport): SequencerStatus {
  const { status, state, exitCode, infoFlags, warnFlags, errFlags, log } =
    native.sequencerReportGet(report);
  return {
    status: STATUSES[status],
    state: STATES[state],
    exitCode,
    infoFlags: infoFlags as string[],
    warnFlags: warnFlags as string[],
    errFlags: errFlags as string[],
    log: log ?? '',
  };
}

/**
 * Copies what a sequencer acquired out of the library, by the name of each acquisition.
 *
 * @internal
 */
export function readAcquisitions(handle: QraceControlAcquisitions): Map<string, Acquisition> {
  const acquisitions = new Map<string, Acquisition>();
  const count = native.acquisitionsGetCount(handle);
  for (let index = 0; index < count; index++) {
    const acquisition = native.acquisitionsGet(handle, index);
    acquisitions.set(acquisition.name!, readAcquisition(acquisition));
  }
  return acquisitions;
}

function readAcquisition(acquisition: QraceControlAcquisition): Acquisition {
  const { index, scopePath0, scopePath1, integrationPath0, integrationPath1 } = acquisition;
  const { threshold, avgCnt } = acquisition;
  const integration = { path0: integrationPath0, path1: integrationPath1 };
  return {
    index,
    acquisition: {
      scope: { path0: scopePath0, path1: scopePath1 },
      bins: { integration, threshold, avgCnt },
    },
  };
}

function makeSequence(values: SequenceValues): QraceControlSequence {
  checkOptions(values, 'a sequence', SEQUENCE_NAMES);
  const { program, waveforms = {}, weights = {}, acquisitions = {} } = values;
  return callLayer(() =>
    native.sequenceNew(
      program,
      writeNamed<QraceControlWaveform>(waveforms, 'waveforms', WAVEFORM_NAMES),
      writeNamed<QraceControlWaveform>(weights, 'weights', WAVEFORM_NAMES),
      writeNamed<QraceControlAcquisitionSpec>(acquisitions, 'acquisitions', ACQUISITION_NAMES),
    ),
  );
}

/**
 * Each value of an object written by name, as the list of them that the C ABI takes. A value has
 * no other names than `names`.
 */
function writeNamed<T>(
  values: Readonly<Record<string, object>>,
  name: string,
  names: readonly string[],
): T[] {
  const named = Object.entries(checkPlainObject(values, name));
  return named.map(([key, value]) => {
    checkOptions(value, `'${key}' of the ${name}`, names);
    return { ...(value as T), name: key };
  });
}
