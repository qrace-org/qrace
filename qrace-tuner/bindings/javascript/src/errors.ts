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

import type { RfqTunerStatus } from '../generated/rfqontrol_tuner/index.js';

/** What went wrong, as a program may want to tell them apart. */
export type ErrorKind =
  | 'connection'
  | 'timeout'
  | 'protocol'
  | 'instrument'
  | 'unsupported'
  | 'invalid input'
  | 'internal error'
  | 'stopped'
  | 'io'
  | 'analysis failed';

/** The kind of each status of the C ABI. A call that is refused has another than `OK`. */
const KINDS: Record<RfqTunerStatus, ErrorKind> = {
  0: 'internal error',
  1: 'connection',
  2: 'timeout',
  3: 'protocol',
  4: 'instrument',
  5: 'unsupported',
  6: 'invalid input',
  7: 'internal error',
  8: 'stopped',
  9: 'io',
  10: 'analysis failed',
};

/** The library refused what it was asked, an instrument failed, or a node did not calibrate an element. */
export class RfqontrolTunerError extends Error {
  readonly kind: ErrorKind;

  constructor(message: string, kind: ErrorKind) {
    super(message);
    this.name = 'RfqontrolTunerError';
    this.kind = kind;
  }
}

/**
 * The error of what the library says of a call it refused, or of an element that is not calibrated. The generated layer
 * calls this with `new`, which gives what a function returns.
 *
 * @internal
 */
export function LibraryError(status: RfqTunerStatus, message: string): RfqontrolTunerError {
  return new RfqontrolTunerError(message, KINDS[status]);
}
