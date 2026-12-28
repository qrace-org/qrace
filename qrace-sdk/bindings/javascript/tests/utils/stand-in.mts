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

import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createInterface } from 'node:readline';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('../../../../', import.meta.url));
const COMMAND = ['run', '--quiet', '--release', '--locked', '--package', 'alqontrol-stand-in'];

/** The private key of `lab`, a client that the stand-in knows. */
export const CLIENT_KEY = `${ROOT}crates/remote/stand-in/client_key.pem`;

/** A stand-in for a server that knows quantum computers: `crates/remote/stand-in`. */
export interface StandIn {
  url: string;
  stop(): Promise<void>;
}

export async function startStandIn(): Promise<StandIn> {
  const process = spawn('cargo', COMMAND, { cwd: ROOT, stdio: ['pipe', 'pipe', 'inherit'] });
  const [url] = (await once(createInterface(process.stdout), 'line')) as [string];
  return {
    url,
    async stop() {
      const exited = once(process, 'exit');
      // It stops when its input ends.
      process.stdin.end();
      await exited;
    },
  };
}
