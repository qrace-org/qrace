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

/**
 * What an argument must be, checked before it reaches the library. Each check gives the value back, or throws an
 * `RfqontrolTunerError` that names the argument.
 */

import { RfqontrolTunerError } from './errors.js';

/** The error of a value that cannot be used. */
export function refuse(message: string): RfqontrolTunerError {
  return new RfqontrolTunerError(`invalid input: ${message}`, 'invalid input');
}

/** A text without a zero byte, at which the library would stop reading. */
export function checkText(value: unknown, name: string): string {
  if (typeof value !== 'string') {
    throw refuse(`${name} must be a text, not ${describe(value)}`);
  }
  if (value.includes('\0')) {
    throw refuse(`${name} has a zero byte in it`);
  }
  return value;
}

/** An array of texts. */
export function checkTexts(value: unknown, name: string): string[] {
  if (!Array.isArray(value)) {
    throw refuse(`${name} must be an array of texts, not ${describe(value)}`);
  }
  return Array.from(value, (text, index) => checkText(text, `${name}[${index}]`));
}

/** An object written as `{ ... }`, and not a `Map`, an array or another class of object. */
export function checkPlainObject(value: unknown, name: string): Record<string, unknown> {
  if (!isPlainObject(value)) {
    throw refuse(`${name} must be a plain object, not ${describe(value)}`);
  }
  return value;
}

/** A plain object that has no other names than these. */
export function checkOptions(value: unknown, name: string, allowedNames: readonly string[]): void {
  for (const given of Object.keys(checkPlainObject(value, name))) {
    if (!allowedNames.includes(given)) {
      throw refuse(`${name} has no '${given}', only ${allowedNames.join(', ')}`);
    }
  }
}

/** An object of a class of this package. */
export function checkInstance<T>(value: unknown, type: Function & { prototype: T }, name: string): T {
  if (!(value instanceof type)) {
    throw refuse(`${name} must be a ${type.name}, not ${describe(value)}`);
  }
  return value as T;
}

/** What the library keeps for an object that a function gives. `origin` is that function. */
export function checkHandle<T>(value: T, type: Function, name: string, origin: string): T {
  if (!(value instanceof type)) {
    throw refuse(`a ${name} is not made with new: ${origin} gives one`);
  }
  return value;
}

/** A value as a message names it. */
export function describe(value: unknown): string {
  switch (typeof value) {
    case 'string':
      return JSON.stringify(value);
    case 'bigint':
      return `${value}n`;
    case 'function':
      return 'a function';
    case 'object':
      return value === null ? 'null' : describeObject(value);
    default:
      return String(value);
  }
}

function describeObject(value: object): string {
  if (isPlainObject(value)) {
    return 'a plain object';
  }
  if (Array.isArray(value)) {
    return 'an array';
  }
  return `an object of the class ${value.constructor.name}`;
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  const prototype = Object.getPrototypeOf(value);
  // Only `Object.prototype` has no prototype of its own, in this realm or in another.
  return prototype === null || Object.getPrototypeOf(prototype) === null;
}
