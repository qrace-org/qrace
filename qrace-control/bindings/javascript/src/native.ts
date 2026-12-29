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

/** The library and its twin: the generated layers, with the addons built for this system. */

import { join } from 'node:path';

import type * as generated from '../generated/qrace_control/index.js';
import type * as generatedTwin from '../generated/qrace_twin/index.js';

/** The systems the package holds addons for, by Node's names of them. */
const SYSTEMS = ['darwin-arm64', 'linux-arm64', 'linux-x64'];

/**
 * Each function of the C ABI, as the generated `index.d.ts` declares it. What the library
 * refuses is thrown as a `ControlError`.
 *
 * @internal
 */
export const native: typeof generated = loadLayer('qrace_control.js');

/** The version of the library. */
export const version: string = native.version;

/**
 * Each function of the twin's C ABI. It is loaded when it is asked for, as a program that runs on
 * a cluster has no use for it.
 *
 * @internal
 */
export function loadTwin(): typeof generatedTwin {
  return loadLayer('qrace_twin.js');
}

function loadLayer(file: string) {
  const system = `${process.platform}-${process.arch}`;
  if (!SYSTEMS.includes(system)) {
    throw new Error(`qrace-control is not built for ${system}, only for ${SYSTEMS.join(', ')}`);
  }
  return require(join(__dirname, '..', 'native', system, file));
}
