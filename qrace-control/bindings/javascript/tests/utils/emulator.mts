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

/** The emulator of qrace-control, run as a program of its own. */

import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
import { fileURLToPath } from 'node:url';

const REPOSITORY = fileURLToPath(new URL('../../../../', import.meta.url));
const TARGET = process.env['CARGO_TARGET_DIR'] ?? `${REPOSITORY}target`;
const EMULATOR_PATH = process.env['QRACE_INSTRUMENTS_EMULATOR'] ?? `${TARGET}/release/qrace-instruments-emulator`;

/** The files of the examples of the Rust library, by name. */
export function getDataPath(name: string): string {
  return `${REPOSITORY}crates/interface/rust/examples/data/${name}`;
}

/**
 * Starts an emulator of `qblox` or `spirack`, which runs until it is disposed of, and gives where
 * it listens.
 */
export async function startEmulator(...given: string[]): Promise<{ address: string } & Disposable> {
  const emulator = spawn(EMULATOR_PATH, given, { stdio: ['ignore', 'pipe', 'inherit'] });
  for await (const line of createInterface(emulator.stdout)) {
    const address = line.split(' ').at(-1)!;
    return { address, [Symbol.dispose]: () => void emulator.kill('SIGKILL') };
  }
  throw new Error('the emulator said nothing');
}

/** Starts a cluster with a control module in slot 2 and a readout module in slot 4. */
export function startCluster(...modules: string[]): Promise<{ address: string } & Disposable> {
  const slots = modules.length > 0 ? modules : ['2=qcm-rf', '4=qrm-rf'];
  return startEmulator('qblox', '--port', '0', ...slots.flatMap((slot) => ['--module', slot]));
}
