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


/** What went wrong: a value that cannot be used, what is not supported, or a fault of ours. */
export type ErrorKind = 'invalid input' | 'unsupported' | 'internal error';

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
