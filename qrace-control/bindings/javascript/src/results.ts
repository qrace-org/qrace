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

import type { RfqAcquisitionResult, RfqResults } from '../generated/rfqontrol/index.js';
import { native } from './native.js';

/** How an acquisition was made, as qblox-scheduler names it, at the number the C ABI has for it. */
const PROTOCOLS = [
  'SSBIntegrationComplex',
  'NumericalSeparatedWeightedIntegration',
  'ThresholdedIQIntegration',
  'Trace',
  'TriggerCount',
  'ThresholdedTriggerCount',
  'Timetag',
  'TimetagTrace',
] as const;
/** What repeating a program did to an acquisition, at the number the C ABI has for it. */
const BIN_MODES = ['average', 'append', 'distribution'] as const;

export type AcquisitionProtocol = (typeof PROTOCOLS)[number];
export type BinMode = (typeof BIN_MODES)[number];

/** A point in the IQ plane. */
export interface Complex {
  readonly re: number;
  readonly im: number;
}

/** What every result has, whatever it measured. */
interface Measured {
  readonly protocol: AcquisitionProtocol;
  readonly binMode: BinMode;
  /** How many repetitions the values hold: 1 if they were averaged into one. */
  readonly repetitions: number;
}

/**
 * What one acquisition measured. `kind` says what its values are:
 *
 * - `'thresholded'`: 0 or 1 a repetition, or the fraction that were 1.
 * - `'iq'`: points in the IQ plane.
 * - `'counts'`: counts of triggers.
 * - `'distribution'`: how many repetitions had each count of triggers.
 * - `'times'`: times in nanoseconds.
 * - `'time traces'`: the times of the triggers of each window, in nanoseconds.
 *
 * A value nothing was acquired for is NaN.
 */
export type AcquisitionResult = Measured &
  (
    | { readonly kind: 'thresholded' | 'counts' | 'times'; readonly values: number[] }
    | { readonly kind: 'iq'; readonly values: Complex[] }
    | { readonly kind: 'time traces'; readonly values: number[][] }
    | {
        readonly kind: 'distribution';
        readonly counts: number[];
        readonly occurrences: number[];
      }
  );

/** What a run measured, by the label of the acquisition: a bit of the program, as `c[0]`. */
export type Results = Map<string, AcquisitionResult>;

/**
 * Copies the results of a run out of the library.
 *
 * @internal
 */
export function readResults(handle: RfqResults): Results {
  const results: Results = new Map();
  const count = native.resultsGetCount(handle);
  for (let index = 0; index < count; index++) {
    const result = native.resultsGet(handle, index);
    results.set(result.label!, readResult(result));
  }
  return results;
}

function readResult(result: RfqAcquisitionResult): AcquisitionResult {
  const measured = {
    protocol: PROTOCOLS[result.protocol],
    binMode: BIN_MODES[result.binMode],
    repetitions: result.repetitions,
  };
  const kinds = native.RfqValuesKind;
  switch (result.kind) {
    case kinds.IQ:
      return { ...measured, kind: 'iq', values: readPoints(result) };
    case kinds.THRESHOLDED:
      return { ...measured, kind: 'thresholded', values: result.values };
    case kinds.COUNTS:
      return { ...measured, kind: 'counts', values: result.values };
    case kinds.DISTRIBUTION:
      const { counts, occurrences } = result;
      return { ...measured, kind: 'distribution', counts, occurrences };
    case kinds.TIMES:
      return { ...measured, kind: 'times', values: result.values };
    case kinds.TIME_TRACES:
      return { ...measured, kind: 'time traces', values: readTraces(result) };
  }
}

function readPoints(result: RfqAcquisitionResult): Complex[] {
  return result.values.map((re, index) => ({ re, im: result.imaginary[index]! }));
}

/** Cuts the times of all windows, which are one after the other, where each window ends. */
function readTraces(result: RfqAcquisitionResult): number[][] {
  const traces = [];
  let start = 0;
  for (const end of result.traceEnds) {
    traces.push(result.values.slice(start, end));
    start = end;
  }
  return traces;
}
