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

// Tunes a qubit of a chip on rfqontrol's twin, and prints what each node found. It is run in the folder of a test chip,
// crates/tuner/tests/chips/two_transmons.

import { Chip, Twin, Wiring } from '@placeholder/rfqontrol/twin';
import {
  DeviceConfig,
  HardwareConfig,
  NodeConfig,
  Session,
} from '@placeholder/rfqontrol-tuner';

const chip = Chip.fromFile('chip.toml');
const wiring = Wiring.fromFile('wiring.toml');
const twin = await Twin.start(chip, wiring, { cluster: 'cluster0' });
const session = await Session.open({
  qubits: ['q06'],
  deviceConfig: DeviceConfig.fromFile('device_config.toml'),
  nodeConfig: NodeConfig.fromFile('node_config.toml'),
  hardwareConfig: HardwareConfig.fromFile('hardware.json'),
  clusters: { cluster0: twin.clusterAddress },
});

await session.tune('rabi_oscillations', ({ run }) => {
  if (run) {
    printRun(run);
  }
});
console.log(await session.getDeviceFile());

session.close();
twin.stop();

/**
 * Prints what a node found of each qubit, or why it is not calibrated.
 *
 * @param {import('@placeholder/rfqontrol-tuner').NodeRun} run
 */
function printRun({ node, fits, failures }) {
  for (const found of fits.values()) {
    for (const [name, { value }] of found) {
      console.log(`${node}: ${name} = ${value}`);
    }
  }
  for (const [qubit, error] of failures) {
    console.log(`${node} failed for ${qubit}: ${error.message}`);
  }
}
