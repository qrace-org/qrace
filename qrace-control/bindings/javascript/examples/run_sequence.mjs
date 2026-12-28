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

// Runs a sequence file on one sequencer of a cluster and prints what it acquired.
//
//   node examples/run_sequence.mjs ADDRESS SLOT SEQUENCER SEQUENCE
//
// The sequence is such a file as crates/interface/rust/examples/data/sequence.json.

import { Cluster, Sequence } from '@placeholder/rfqontrol';

const [address, slotText, sequencerText, path] = process.argv.slice(2);
if (path === undefined || process.argv.length > 6) {
  console.error('usage: run_sequence.mjs ADDRESS SLOT SEQUENCER SEQUENCE');
  process.exit(1);
}
const slot = Number(slotText);
const sequencer = Number(sequencerText);
const sequence = Sequence.fromFile(path);

const cluster = await Cluster.connect(address);
const { manufacturer, model, firmwareVersion } = await cluster.getIdentity();
console.log(`Connected to ${manufacturer} ${model} (firmware ${firmwareVersion})`);
const modules = await cluster.getModules();
for (const [number, found] of modules) {
  console.log(`  slot ${number}: ${found.model}`);
}

await cluster.uploadSequence(slot, sequencer, sequence);
await cluster.armSequencer(slot, sequencer);
await cluster.startSequencer(slot, sequencer);
const status = await cluster.waitForSequencer(slot, sequencer);
const flags = [...status.infoFlags, ...status.warnFlags, ...status.errFlags].join(', ');
const { state, status: health } = status;
console.log(`Sequencer ${sequencer} in slot ${slot}: ${state} (${health}), flags: ${flags}`);

if (modules.get(slot)?.model === 'cluster_qrm') {
  for (const [name, found] of await cluster.getAcquisitions(slot, sequencer)) {
    const { path0, path1 } = found.acquisition.bins.integration;
    console.log(`${name}: path 0 ${path0}, path 1 ${path1}`);
  }
}
cluster.close();
