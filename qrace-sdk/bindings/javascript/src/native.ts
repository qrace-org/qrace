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


/** The library itself: the generated layer, with the addon built for this system beside it. */

import { join } from 'node:path';

import type * as generated from '../generated/alqontrol/index.js';
import { AlqontrolError, type ErrorKind } from './errors.js';

/** The systems the package holds an addon for, by Node's names of them. */
const SYSTEMS = ['darwin-arm64', 'linux-arm64', 'linux-x64'];

const layer = loadLayer();

/**
 * Each function of the C ABI, as the generated `index.d.ts` declares it. What the library
 * refuses is thrown as an `AlqontrolError`.
 *
 * @internal
 */
export const native = throwOwnErrors(layer);

/** The version of the library. */
export const version: string = layer.version;

function loadLayer(): typeof generated {
  const system = `${process.platform}-${process.arch}`;
  if (!SYSTEMS.includes(system)) {
    throw new Error(`alqontrol is not built for ${system}, only for ${SYSTEMS.join(', ')}`);
  }
  return require(join(__dirname, '..', 'native', system, 'index.js'));
}

/** The same functions, each throwing an `AlqontrolError` for an `AlqError`. */
function throwOwnErrors(functions: typeof generated): typeof generated {
  const wrapped: Record<string, unknown> = { ...functions };
  for (const [name, member] of Object.entries(functions)) {
    if (typeof member === 'function' && !isClass(name)) {
      wrapped[name] = throwOwnError(member as AnyFunction);
    }
  }
  return wrapped as typeof generated;
}

type AnyFunction = (...values: unknown[]) => unknown;

/** The generated layer names a class with a capital, and a function without. */
function isClass(name: string): boolean {
  return /^[A-Z]/.test(name);
}

function throwOwnError(call: AnyFunction): AnyFunction {
  return (...values) => {
    try {
      const result = call(...values);
      return result instanceof Promise ? result.catch(rethrow) : result;
    } catch (error) {
      rethrow(error);
    }
  };
}

function rethrow(error: unknown): never {
  if (error instanceof layer.AlqError) {
    throw new AlqontrolError(error.message, getKind(error.kind), error.line, error.column);
  }
  throw error;
}

function getKind(status: generated.AlqStatus): ErrorKind {
  switch (status) {
    case layer.AlqStatus.INVALID_INPUT:
      return 'invalid input';
    case layer.AlqStatus.UNSUPPORTED:
      return 'unsupported';
    default:
      return 'internal error';
  }
}
