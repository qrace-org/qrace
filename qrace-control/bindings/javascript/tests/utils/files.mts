// This code is part of rfqontrol.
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

import { fileURLToPath } from 'node:url';

/** A chip of two transmons, with what goes with it. */
const DATA = new URL('../../../../crates/twin/twin/examples/data/', import.meta.url);

export const CHIP_PATH = getPath('chip.toml');
export const WIRING_PATH = getPath('wiring.toml');
export const PROGRAM_PATH = getPath('bell.qasm');
export const DEVICE_PATH = getPath('device.json');
export const HARDWARE_PATH = getPath('hardware.json');

function getPath(name: string): string {
  return fileURLToPath(new URL(name, DATA));
}
