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

import type { AlqStatus } from '../generated/alqontrol/index.js';

/**
 * What went wrong: a server that cannot be reached, one that did not answer in time, a failure that
 * a server or a quantum computer reports, a value that cannot be used, what is not supported, or a
 * fault of ours.
 */
export type ErrorKind =
  | 'connection error'
  | 'timeout'
  | 'backend error'
  | 'invalid input'
  | 'unsupported'
  | 'internal error';

/** The kind of each status of the C ABI. A call that is refused has another than `OK`. */
const KINDS: Record<AlqStatus, ErrorKind> = {
  0: 'internal error',
  1: 'connection error',
  2: 'timeout',
  4: 'backend error',
  5: 'unsupported',
  6: 'invalid input',
  7: 'internal error',
};

/**
 * What is thrown when the library refuses what it is asked. A mistake in a program has the
 * `line` and the `column` it is at, from 1; any other has 0.
 */
export class AlqontrolError extends Error {
  readonly kind: ErrorKind;
  readonly line: number;
  readonly column: number;

  constructor(message: string, kind: ErrorKind, line = 0, column = 0) {
    super(message);
    this.name = 'AlqontrolError';
    this.kind = kind;
    this.line = line;
    this.column = column;
  }
}

/**
 * The error of a call the library refused. The generated layer calls this with `new`, which gives
 * what a function returns.
 *
 * @internal
 */
export function LibraryError(
  status: AlqStatus,
  message: string,
  line: number,
  column: number,
): AlqontrolError {
  return new AlqontrolError(message, KINDS[status], line, column);
}
