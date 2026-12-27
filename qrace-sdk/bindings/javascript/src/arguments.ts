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


/**
 * What an argument must be, checked before it reaches the library: JavaScript would turn a value
 * of another type into a number, and run something else than was asked. Each check gives the
 * value back, or throws an `AlqontrolError` that names the argument.
 */

import { AlqontrolError } from './errors.js';

/** The most a signed 32-bit number can be: a fold and an exponent are one in the C ABI. */
const MAX_I32 = 2 ** 31 - 1;
/** The most a 64-bit number without a sign can be. */
const MAX_U64 = 2n ** 64n - 1n;

/** The error of a value that cannot be used. */
export function refuse(message: string): AlqontrolError {
  return new AlqontrolError(`invalid input: ${message}`, 'invalid input');
}

/** A number, for an angle, a chance or a time. */
export function checkNumber(value: unknown, name: string): number {
  if (typeof value !== 'number') {
    throw refuse(`${name} must be a number, not ${describe(value)}`);
  }
  return value;
}

/** Writes an angle as OpenQASM 3 does: a text as it is, and a number as itself. */
export function writeAngle(value: unknown, name: string): string {
  return typeof value === 'string' ? value : String(checkNumber(value, name));
}

/** True or false, and nothing that JavaScript takes for one of them. */
export function checkBoolean(value: unknown, name: string): boolean {
  if (typeof value !== 'boolean') {
    throw refuse(`${name} must be true or false, not ${describe(value)}`);
  }
  return value;
}

/** A whole number from 0 that a number holds exactly: how many there are, or which one. */
export function checkCount(value: unknown, name: string): number {
  if (!isSafeInteger(value) || value < 0) {
    throw refuse(`${name} must be a whole number from 0, not ${describe(value)}`);
  }
  return value;
}

/**
 * A whole number from 0 to 2^64 - 1. One past 2^53 must be a `bigint`: a number does not hold it
 * exactly.
 */
export function checkBigCount(value: unknown, name: string): bigint {
  const isWhole = typeof value === 'bigint' || isSafeInteger(value);
  if (!isWhole || value < 0 || value > MAX_U64) {
    const wanted = 'a whole number from 0, and a bigint from 2^53 to 2^64 - 1';
    throw refuse(`${name} must be ${wanted}, not ${describe(value)}`);
  }
  return BigInt(value);
}

/** How long a line or a row of a drawing is: a whole number from 0, or -1 for no limit. */
export function checkFold(value: unknown, name: string): number {
  if (!isSafeInteger(value) || value < -1 || value > MAX_I32) {
    const wanted = 'a whole number from 0 to 2^31 - 1, or -1';
    throw refuse(`${name} must be ${wanted}, not ${describe(value)}`);
  }
  return value;
}

/** How many times a circuit is done, which is below 0 for its inverse. */
export function checkExponent(value: unknown, name: string): number {
  if (!isSafeInteger(value) || value < -MAX_I32 || value > MAX_I32) {
    const wanted = 'a whole number from -(2^31 - 1) to 2^31 - 1';
    throw refuse(`${name} must be ${wanted}, not ${describe(value)}`);
  }
  return value;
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

/** The numbers of an array. `itemName` is what a message calls one of them. */
export function checkNumbers(value: unknown, name: string, itemName: string): number[] {
  return Array.from(checkList(value, name), (item) => checkNumber(item, itemName));
}

/** The whole numbers from 0 of an array. `itemName` is what a message calls one of them. */
export function checkCounts(value: unknown, name: string, itemName: string): number[] {
  return Array.from(checkList(value, name), (item) => checkCount(item, itemName));
}

/** An array, of whatever is in it. */
export function checkList(value: unknown, name: string): readonly unknown[] {
  if (!Array.isArray(value)) {
    throw refuse(`${name} must be an array, not ${describe(value)}`);
  }
  return value;
}

/** An object written as `{ ... }`, and not a `Map`, a list or another class of object. */
export function checkPlainObject(value: unknown, name: string): Record<string, unknown> {
  if (!isPlainObject(value)) {
    throw refuse(`${name} must be a plain object, not ${describe(value)}`);
  }
  return value;
}

/** The names and the numbers of a plain object, such as the values of parameters. */
export function checkNamedNumbers(
  value: unknown,
  name: string,
): { names: string[]; numbers: number[] } {
  const names: string[] = [];
  const numbers: number[] = [];
  for (const [itemName, item] of Object.entries(checkPlainObject(value, name))) {
    names.push(checkText(itemName, `a name of ${name}`));
    numbers.push(checkNumber(item, `the value of '${itemName}'`));
  }
  return { names, numbers };
}

/** A plain object that has no other names than these. */
export function checkOptions(
  value: unknown,
  name: string,
  allowedNames: readonly string[],
): void {
  for (const given of Object.keys(checkPlainObject(value, name))) {
    if (!allowedNames.includes(given)) {
      throw refuse(`${name} has no '${given}', only ${allowedNames.join(', ')}`);
    }
  }
}

/** An object of a class of this package. */
export function checkInstance<T>(
  value: unknown,
  type: Function & { prototype: T },
  name: string,
): T {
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

/** What the library keeps for an object, unless the object was closed. */
export function checkOpen<T extends { isClosed: boolean }>(handle: T, name: string): T {
  if (handle.isClosed) {
    throw refuse(`the ${name} is closed`);
  }
  return handle;
}

function isSafeInteger(value: unknown): value is number {
  return Number.isSafeInteger(value);
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  const prototype = Object.getPrototypeOf(value);
  // Only `Object.prototype` has no prototype of its own, in this realm or in another.
  return prototype === null || Object.getPrototypeOf(prototype) === null;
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
