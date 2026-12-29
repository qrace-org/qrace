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

import type { QraceControlStatus } from '../generated/qrace_control/index.js';
import type { QraceTwinStatus } from '../generated/qrace_twin/index.js';

/** What went wrong, as a program may want to tell them apart. */
export type ErrorKind =
  | 'connection'
  | 'timeout'
  | 'protocol'
  | 'instrument'
  | 'unsupported'
  | 'invalid input'
  | 'internal error'
  | 'stopped';

/** The kind of each status of the C ABI. A call that is refused has another than `OK`. */
const KINDS: Record<QraceControlStatus, ErrorKind> = {
  0: 'internal error',
  1: 'connection',
  2: 'timeout',
  3: 'protocol',
  4: 'instrument',
  5: 'unsupported',
  6: 'invalid input',
  7: 'internal error',
  8: 'stopped',
};

/** The same of the twin's C ABI. */
const TWIN_KINDS: Record<QraceTwinStatus, ErrorKind> = {
  0: 'internal error',
  1: 'invalid input',
  2: 'connection',
  3: 'internal error',
};

/**
 * What is thrown when the library refuses what it is asked, or an instrument fails. A mistake in
 * a program has the `line` and the `column` it is at, from 1; any other has 0. `detail` is what a
 * program was refused for, if the library says more of it.
 */
export class ControlError extends Error {
  readonly kind: ErrorKind;
  readonly line: number;
  readonly column: number;
  readonly detail: unknown;

  constructor(message: string, kind: ErrorKind, line = 0, column = 0, detail: unknown = null) {
    super(message);
    this.name = 'ControlError';
    this.kind = kind;
    this.line = line;
    this.column = column;
    this.detail = detail;
  }
}

/**
 * The error of a call the library refused. The generated layer calls this with `new`, which gives
 * what a function returns.
 *
 * @internal
 */
export function LibraryError(
  status: QraceControlStatus,
  message: string,
  line: number,
  column: number,
  detail: string | null,
): ControlError {
  return new ControlError(message, KINDS[status], line, column, readDetail(detail));
}

/**
 * The error of a call the twin refused, as `LibraryError` is of the library's.
 *
 * @internal
 */
export function TwinLibraryError(status: QraceTwinStatus, message: string): ControlError {
  return new ControlError(message, TWIN_KINDS[status]);
}

function readDetail(detail: string | null): unknown {
  return detail === null ? null : JSON.parse(detail);
}
