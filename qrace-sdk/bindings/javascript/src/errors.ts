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

import type * as generated from '../generated/alqontrol/index.js';
import { native } from './native.js';

/**
 * What is thrown when the library refuses what it is asked, with the `kind` of the failure. A
 * mistake in a program has the `line` and the `column` it is at, from 1; any other has 0.
 */
export const AlqError: typeof generated.AlqError = native.AlqError;
export type AlqError = generated.AlqError;

/** The kinds of failure: `error.kind === AlqStatus.INVALID_INPUT`. */
export const AlqStatus: typeof generated.AlqStatus = native.AlqStatus;
export type AlqStatus = generated.AlqStatus;
