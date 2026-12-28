// This code is part of rfqontrol-tuner.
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

import type { RfqTunerFits, RfqTunerRun } from '../generated/rfqontrol_tuner/index.js';
import { checkText } from './arguments.js';
import { copyDataset, type Dataset } from './dataset.js';
import { LibraryError, type RfqontrolTunerError } from './errors.js';
import { native } from './native.js';

/** A value that a node found. */
export interface Fit {
  readonly value: number;
  /** Its standard error. Left out if the fit gives none. */
  readonly error?: number;
}

/** What a node found of one qubit or coupler, by name. */
export type Fits = Map<string, Fit>;

/** What a node measured, and what it found in that. */
export interface NodeRun {
  readonly node: string;
  readonly dataset: Dataset;
  /** What it found of each qubit or coupler that it calibrated. */
  readonly fits: Map<string, Fits>;
  /** Why each other one is not calibrated. */
  readonly failures: Map<string, RfqontrolTunerError>;
}

/** Analyses a recorded dataset, in a folder, for one qubit or coupler, as `node` does. It needs no instrument. */
export async function analyse(node: string, folder: string, element: string): Promise<Fits> {
  checkText(node, 'node');
  checkText(element, 'element');
  using dataset = await native.datasetRead(checkText(folder, 'folder'));
  return takeFits(await native.analyse(node, dataset, element));
}

/**
 * Copies a run out of the library, and frees that of the library.
 *
 * @internal
 */
export function takeRun(handle: RfqTunerRun): NodeRun {
  using run = handle;
  using dataset = native.runGetDataset(run);
  const fits = new Map<string, Fits>();
  const failures = new Map<string, RfqontrolTunerError>();
  const count = native.runGetCount(run);
  for (let index = 0; index < count; index++) {
    const { element, status, message } = native.runGet(run, index);
    if (status === native.RfqTunerStatus.OK) {
      fits.set(element!, takeFits(native.runGetFits(run, index)));
    } else {
      failures.set(element!, LibraryError(status, message!));
    }
  }
  return { node: native.runGetNode(run)!, dataset: copyDataset(dataset), fits, failures };
}

/** Copies fits out of the library, and frees those of the library. */
function takeFits(handle: RfqTunerFits): Fits {
  using found = handle;
  const fits: Fits = new Map();
  const count = native.fitsGetCount(found);
  for (let index = 0; index < count; index++) {
    const { name, value, error, hasError } = native.fitsGet(found, index);
    fits.set(name!, hasError ? { value, error } : { value });
  }
  return fits;
}
