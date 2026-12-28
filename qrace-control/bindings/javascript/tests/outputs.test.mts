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

/** The bits of a register joined, and the outputs of a program worked out from its results. */

import assert from 'node:assert/strict';
import { test } from 'node:test';

import {
  type AcquisitionResult,
  Cluster,
  computeOutputs,
  DeviceConfig,
  joinBits,
  type Results,
  RfqontrolError,
} from '@placeholder/rfqontrol';
import { Chip, Twin, Wiring } from '@placeholder/rfqontrol/twin';
import { CHIP_PATH, DEVICE_PATH, WIRING_PATH } from './utils/files.mts';
import { compileForCluster } from './utils/programs.mts';

const SHOTS = 20;
const WITH_OUTPUTS = `
  qubit q; bit c; reset q; x q; c = measure q;
  output int[8] sign; sign = 1 - 2 * int(c);
  output float angle_; angle_ = pi * float(int(c));
  output array[uint, 2] pair; pair[0] = int(c); pair[1] = 2;
  output bit copy; copy = c;
`;

/** What a bit was measured as in each repetition. */
function getBit(values: number[], repetitions: number): AcquisitionResult {
  return { protocol: 'ThresholdedIQIntegration', binMode: 'append', repetitions, kind: 'thresholded', values };
}

/** Checks that a call is refused, as invalid input if not said, with a message that has a text in it. */
async function assertRefused(call: Promise<unknown>, text: string, kind = 'invalid input') {
  await assert.rejects(call, (error) => {
    assert.ok(error instanceof RfqontrolError && error.kind === kind, String(error));
    assert.ok(error.message.includes(text), error.message);
    return true;
  });
}

test('the bits of a register are one number for each repetition', async () => {
  const results: Results = new Map([
    ['c[0]', getBit([1, 0, 1], 3)],
    ['c[2]', getBit([0, 1, 1], 3)],
    ['c[63]', getBit([0, 0, 1], 3)],
    // Measured into twice in each repetition: the last is what the bit ends as.
    ['twice', getBit([0, 1, 1, 0, 1, 1], 3)],
    ['d', getBit([1, NaN, 1], 3)],
    ['iq', { protocol: 'SSBIntegrationComplex', binMode: 'average', repetitions: 1, kind: 'iq', values: [{ re: 0.5, im: 0.25 }] }],
  ]);

  assert.deepEqual(await joinBits(results, 'c'), [1n, 4n, 2n ** 63n + 5n]);
  assert.deepEqual(await joinBits(results, 'twice'), [1n, 0n, 1n]);
  await assertRefused(joinBits(results, 'd'), "'d' is NaN in repetition 1, not 0 or 1");
  await assertRefused(joinBits(results, 'iq'), "'iq' is not a bit: it is measured with the protocol SSBIntegrationComplex");
  await assertRefused(joinBits(results, 'e'), "the results have no bit of 'e'");
});

test('time traces of many windows are taken in little time', async () => {
  const values = Array.from({ length: 16384 }, (_, window) => [window, window + 0.5]);
  const traces = { protocol: 'TimetagTrace', binMode: 'append', repetitions: 1, kind: 'time traces', values } as const;
  const results: Results = new Map([['c', getBit([1, 0], 2)], ['traces', traces]]);

  const start = performance.now();
  assert.deepEqual(await joinBits(results, 'c'), [1n, 0n]);

  assert.ok(performance.now() - start < 1000, `${performance.now() - start} ms`);
  await assertRefused(joinBits(results, 'traces'), "'traces' is not a bit");
});

test('what is not results is not joined', async () => {
  const wrongProtocol = new Map([['c', { ...getBit([1], 1), protocol: 'Thresholded' }]]);

  await assertRefused(joinBits([] as never, 'c'), 'results must be a Map');
  await assertRefused(joinBits(new Map(), 1 as never), 'register must be a text');
  await assertRefused(joinBits(wrongProtocol as never, 'c'), 'a protocol is one of SSBIntegrationComplex');
});

test('a program runs and its outputs are worked out from the bits of each shot', async () => {
  const instructions = await compileForCluster(WITH_OUTPUTS, { repetitions: SHOTS });
  using twin = await Twin.start(Chip.fromFile(CHIP_PATH), Wiring.fromFile(WIRING_PATH));
  using cluster = await Cluster.connect(twin.clusterAddress);
  const results = await cluster.run(instructions);
  const measured = results.get('c')!;
  assert.ok(measured.kind === 'thresholded');
  const bits = measured.values;

  const outputs = await computeOutputs(WITH_OUTPUTS, results, { repetitions: SHOTS });

  const sign = outputs.get('sign')!;
  assert.deepEqual([sign.kind, sign.width, sign.shape], ['int', 8, []]);
  assert.deepEqual(sign.values, bits.map((bit) => BigInt(1 - 2 * bit)));
  assert.deepEqual(outputs.get('angle_')!.values, bits.map((bit) => Math.PI * bit));
  assert.deepEqual(outputs.get('pair')!.shape, [2]);
  assert.deepEqual(outputs.get('pair')!.values, bits.flatMap((bit) => [BigInt(bit), 2n]));
  assert.deepEqual(outputs.get('copy')!.values, bits.map((bit) => bit === 1));
  assert.equal(outputs.get('copy')!.width, undefined);
  await assertRefused(computeOutputs(WITH_OUTPUTS, new Map(), { repetitions: SHOTS }), "no bit 'c'");
});

test('a duration of a gate is worked out for a device', async () => {
  const program = 'qubit q; bit c; output int n; delay[durationof({ x q; })] q; n = 1; c = measure q;';
  const results = new Map([['c', getBit([0], 1)]]);
  const device = DeviceConfig.fromFile(DEVICE_PATH);

  const outputs = await computeOutputs(program, results, { device });

  assert.deepEqual(outputs.get('n')!.values, [1n]);
  await assertRefused(computeOutputs(program, results), 'without the device', 'unsupported');
  await assertRefused(computeOutputs(program, results, { divice: device } as never), "options has no 'divice'");
});
