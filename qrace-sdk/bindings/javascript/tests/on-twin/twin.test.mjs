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

// A circuit gives the same counts simulated and on rfqontrol's twin of a chip.
// scripts/test-on-twin.sh runs this, beside the files of `examples/twin/`.

import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import {
  getCountsOfShots,
  QuantumCircuit,
  simulate,
  Target,
  transpile,
} from '@placeholder/alqontrol';
import { Cluster, compile, DeviceConfig, HardwareConfig } from '@placeholder/rfqontrol';
import { Chip, Twin, Wiring } from '@placeholder/rfqontrol/twin';

const SHOTS = 500;
/** The most shots that may differ: the gates and the readout are as good as a chip's. */
const MAX_DIFFERENCE = SHOTS / 10;

const device = DeviceConfig.fromFile('device.json');
const hardware = HardwareConfig.fromFile('hardware.json');
const chip = Chip.fromFile('chip.toml');
const wiring = Wiring.fromFile('wiring.toml');

const CIRCUITS = {
  'a Bell pair': 'h q[0]; cx q[0], q[1]; c = measure q;',
  'a Bell pair in the X basis': 'h q[0]; cx q[0], q[1]; h q; c = measure q;',
  'a search that finds 10':
    'h q; x q[0]; cz q[0], q[1]; x q[0]; h q; x q; cz q[0], q[1]; x q; h q; c = measure q;',
  'a qubit flipped where another was 1':
    'h q[0]; c[0] = measure q[0]; if (c[0]) { x q[1]; } c[1] = measure q[1];',
};

for (const [name, statements] of Object.entries(CIRCUITS)) {
  test(`${name} is counted on the twin as it is simulated`, async () => {
    const program = `include "stdgates.inc"; qubit[2] q; bit[2] c; ${statements}`;
    const circuit = QuantumCircuit.fromQasm(program);

    const simulated = (await simulate(circuit, { shots: SHOTS, seed: 1 })).getCounts();
    const measured = await runOnTwin(circuit);

    const difference = countDifferingShots(simulated, measured);
    assert.ok(difference <= MAX_DIFFERENCE, `${difference} of ${SHOTS} shots differ`);
  });
}

test('the example in the documentation runs as it is written', () => {
  const page = readFileSync('running-on-hardware.md', 'utf8');
  const [, code] = page.match(/^```js\n(.*?)^```$/ms);

  const output = execFileSync(process.execPath, ['--input-type=module', '--eval', code]);

  assert.match(String(output), /'11' => /);
});

/** Fits a circuit to the chip, runs it there, and counts what it measured. */
async function runOnTwin(circuit) {
  const { circuit: fitted } = await transpile(circuit, Target.fromDeviceConfig(device.toJson()));
  const compiled = await compile(fitted.toQasm(), device, hardware, { repetitions: SHOTS });
  const twin = await Twin.start(chip, wiring, { seed: 7 });
  const cluster = await Cluster.connect(twin.clusterAddress);
  const results = await cluster.run(compiled.clusters.get('cluster'), 60);
  cluster.close();
  twin.stop();
  const bits = Array.from(results, ([bit, result]) => [bit, result.values]);
  return getCountsOfShots(fitted, Object.fromEntries(bits));
}

/** How many shots of one run would need another value for its counts to be the other's. */
function countDifferingShots(counts, others) {
  let difference = 0;
  for (const [value, count] of counts) {
    difference += Math.max(0, count - (others.get(value) ?? 0));
  }
  return difference;
}
