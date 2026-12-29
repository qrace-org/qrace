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

/** What the functions of the operations share. */

import type { QraceControlOperation } from '../../generated/qrace_control/index.js';
import { callLayer, checkOptions, checkPlainObject, findNumber } from '../arguments.js';
import type { Complex } from '../results.js';
import { Operation } from '../schedule.js';

/**
 * Makes an operation of options that have no other names than `names`.
 *
 * @internal
 */
export function make<T>(
  options: T,
  name: string,
  names: readonly string[],
  call: (options: T) => QraceControlOperation,
): Operation {
  checkOptions(options, `the options of ${name}`, names);
  return new Operation(callLayer(() => call(options)));
}

/**
 * A number as the complex number it is.
 *
 * @internal
 */
export function toComplex(value: number | Complex): Complex {
  return typeof value === 'number' ? { re: value, im: 0 } : value;
}

/**
 * The number the C ABI has for a name of an enum, or 0, which is its default, for none.
 *
 * @internal
 */
export function findOptional(
  names: readonly string[],
  name: string | undefined,
  what: string,
): number {
  return name === undefined ? 0 : findNumber(names, name, what, 1);
}

/**
 * The names of an object and their values, as the two lists the C ABI takes.
 *
 * @internal
 */
export function splitNamed(
  values: Readonly<Record<string, number>>,
  name: string,
): [string[], number[]] {
  const named = checkPlainObject(values, name) as Record<string, number>;
  return [Object.keys(named), Object.values(named)];
}
