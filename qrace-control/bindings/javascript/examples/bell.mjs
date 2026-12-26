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

// Entangles two qubits of a chip that the twin plays, so that it needs no hardware. The files it
// reads are in crates/twin/twin/examples/data, and are looked for where it is run.

import { readFileSync } from 'node:fs';

import { Cluster, compile, DeviceConfig, HardwareConfig } from '@placeholder/rfqontrol';
import { Chip, Twin, Wiring } from '@placeholder/rfqontrol/twin';

const program = readFileSync('bell.qasm', 'utf8');
const device = DeviceConfig.fromFile('device.json');
const hardware = HardwareConfig.fromFile('hardware.json');
const compiled = await compile(program, device, hardware, { repetitions: 200 });

const chip = Chip.fromFile('chip.toml');
const wiring = Wiring.fromFile('wiring.toml');
const twin = await Twin.start(chip, wiring, { seed: 7 });
const cluster = await Cluster.connect(twin.clusterAddress);
for (const instructions of compiled.clusters.values()) {
  const results = await cluster.run(instructions);
  for (const [bit, result] of results) {
    if (result.kind === 'thresholded') {
      const ones = result.values.filter((value) => value === 1).length;
      console.log(`${bit} was 1 in ${ones} of ${result.repetitions} runs`);
    }
  }
}
cluster.close();
twin.stop();
