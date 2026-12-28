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

import { compile, type CompileOptions, DeviceConfig, HardwareConfig } from '@placeholder/rfqontrol';
import type { ClusterInstructions } from '@placeholder/rfqontrol';
import { DEVICE_PATH, HARDWARE_PATH } from './files.mts';

/** Puts a qubit in 1 and reads it. */
export const ONE = `OPENQASM 3;
include "stdgates.inc";
qubit q;
bit c;
reset q;
x q;
c = measure q;
`;

/** Compiles a program for the cluster of the test chip. */
export async function compileForCluster(
  program: string,
  options: CompileOptions = {},
): Promise<ClusterInstructions> {
  const device = DeviceConfig.fromFile(DEVICE_PATH);
  const hardware = HardwareConfig.fromFile(HARDWARE_PATH);
  const compiled = await compile(program, device, hardware, options);
  return compiled.clusters.get('cluster')!;
}
