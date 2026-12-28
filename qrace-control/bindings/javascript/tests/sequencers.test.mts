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

/** Sequencers run one by one, and the settings of a cluster, on an emulated cluster. */

import assert from 'node:assert/strict';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import { Cluster, RfqontrolError, Sequence } from '@placeholder/rfqontrol';
import { startCluster } from './utils/emulator.mts';

/** A module that only plays, and one that reads. */
const QCM_SLOT = 8;
const QRM_SLOT = 10;
const EMPTY_SLOT = 7;
const SEQUENCER = 0;
const BIN_COUNT = 10;
const PROGRAM = `
          move    0, R0     # bin
          move    10, R1    # bins left
          move    0, R2     # weight
    shot: play    0, 0, 4
          acquire_weighed 0, R0, R2, R2, 100
          add     R0, 1, R0
          wait    1000
          loop    R1, @shot
          stop
`;
const SEQUENCE = {
  program: PROGRAM,
  waveforms: { block: { data: Array(4).fill(0.5), index: 0 } },
  weights: { flat: { data: Array(4).fill(1.0), index: 0 } },
  acquisitions: { averaged: { numBins: BIN_COUNT, index: 0 }, single: { numBins: 1, index: 1 } },
};

/** Connects to an emulated cluster of its own, with the two modules above. */
async function connectToCluster() {
  using stack = new DisposableStack();
  const emulator = stack.use(await startCluster(`${QCM_SLOT}=qcm`, `${QRM_SLOT}=qrm`));
  const cluster = stack.use(await Cluster.connect(emulator.address, { timeout: 5 }));
  // What was started is stopped here if a line above throws, and by the test if none does.
  const started = stack.move();
  return { cluster, [Symbol.dispose]: () => started.dispose() };
}

/** Checks that a call is refused, with an error of a kind whose message matches. */
async function assertRefused(call: Promise<unknown>, kind: string, message: RegExp = /./) {
  await assert.rejects(call, (error) => {
    assert.ok(error instanceof RfqontrolError, String(error));
    assert.equal(error.kind, kind, error.message);
    assert.match(error.message, message);
    return true;
  });
}

test('a sequence runs and its acquisitions come back', async () => {
  using connected = await connectToCluster();
  const { cluster } = connected;

  await cluster.uploadSequence(QRM_SLOT, SEQUENCER, new Sequence(SEQUENCE));
  await cluster.armSequencer(QRM_SLOT, SEQUENCER);
  const armed = await cluster.getSequencerStatus(QRM_SLOT, SEQUENCER);
  await cluster.startSequencer(QRM_SLOT, SEQUENCER);
  const stopped = await cluster.waitForSequencer(QRM_SLOT, SEQUENCER, 5);
  const acquisitions = await cluster.getAcquisitions(QRM_SLOT, SEQUENCER);
  await cluster.stopSequencer(QRM_SLOT, SEQUENCER);
  await cluster.checkErrorQueue();

  assert.deepEqual([armed.state, armed.status], ['ARMED', 'OKAY']);
  assert.deepEqual([stopped.state, stopped.status], ['STOPPED', 'OKAY']);
  assert.deepEqual(stopped.errFlags, []);
  assert.deepEqual([...acquisitions.keys()].sort(), ['averaged', 'single']);
  const { bins } = acquisitions.get('averaged')!.acquisition;
  assert.equal(bins.integration.path0.length, BIN_COUNT);
  assert.equal(bins.integration.path1.length, BIN_COUNT);
  assert.equal(bins.threshold.length, BIN_COUNT);
  // Nothing is connected to the input: each bin holds one acquisition of silence.
  assert.deepEqual(bins.avgCnt, Array(BIN_COUNT).fill(1));
  assert.equal(bins.integration.path0[0], 0);
  // Nothing was acquired into the other, and an empty bin must not read as a measured zero.
  const single = acquisitions.get('single')!;
  assert.ok(Number.isNaN(single.acquisition.bins.integration.path0[0]));
  assert.equal(single.index, 1);
  assert.deepEqual(single.acquisition.scope.path0, { data: [], isOutOfRange: false, avgCnt: 0 });
});

test('every sequencer is started and stopped, and a scope kept', async () => {
  using connected = await connectToCluster();
  const { cluster } = connected;

  await cluster.uploadSequence(QRM_SLOT, SEQUENCER, new Sequence(SEQUENCE));
  await cluster.armSequencer(QRM_SLOT, SEQUENCER);
  await cluster.startAllSequencers();
  await cluster.waitForSequencer(QRM_SLOT, SEQUENCER, 5);
  await cluster.storeScopeAcquisition(QRM_SLOT, SEQUENCER, 'single');
  const stored = await cluster.getAcquisitions(QRM_SLOT, SEQUENCER);
  await cluster.deleteAcquisitionData(QRM_SLOT, SEQUENCER);
  const deleted = await cluster.getAcquisitions(QRM_SLOT, SEQUENCER);
  await cluster.armSequencer(QRM_SLOT, SEQUENCER);
  await cluster.stopAllSequencers();
  const stopped = await cluster.getSequencerStatus(QRM_SLOT, SEQUENCER);
  await cluster.checkErrorQueue();

  assert.equal(stored.get('single')!.acquisition.scope.path0.data.length, 16384);
  assert.deepEqual(deleted.get('averaged')!.acquisition.bins.avgCnt, Array(BIN_COUNT).fill(0));
  assert.equal(stopped.state, 'STOPPED');
});

test('a sequence needs only a program, and is read from a sequence file', async () => {
  using connected = await connectToCluster();
  const { cluster } = connected;
  const folder = mkdtempSync(join(tmpdir(), 'rfqontrol-'));
  const path = join(folder, 'sequence.json');
  const acquisitions = { averaged: { num_bins: BIN_COUNT, index: 0 }, single: { num_bins: 1, index: 1 } };
  writeFileSync(path, JSON.stringify({ ...SEQUENCE, acquisitions }));

  await cluster.uploadSequence(QCM_SLOT, SEQUENCER, new Sequence({ program: 'wait 100\nstop' }));
  await cluster.uploadSequence(QRM_SLOT, SEQUENCER, Sequence.fromFile(path));
  rmSync(folder, { recursive: true });

  assert.deepEqual([...(await cluster.getAcquisitions(QRM_SLOT, SEQUENCER)).keys()].sort(), ['averaged', 'single']);
});

test('a sequence file that is wrong is refused', () => {
  const refused: [string, RegExp][] = [
    ['{"program": "stop", "waveforms": {"a": {"data": []}, "a": {"data": []}}}', /waveforms: 'a' is given twice/],
    ['{"program": "stop", "waveforms": {"a": {"data": [], "indx": 0}}}', /waveforms\/a: there is no attribute 'indx'/],
    ['{"program": "stop", "acquisitions": {"a": {"numBins": 1}}}', /acquisitions\/a/],
    ['["stop"]', /expected an object/],
  ];

  for (const [text, message] of refused) {
    assert.throws(() => Sequence.fromJson(text), (error) => {
      assert.ok(error instanceof RfqontrolError && error.kind === 'invalid input', String(error));
      assert.match(error.message, message);
      return true;
    });
  }
  assert.throws(() => Sequence.fromJson(7 as never), /text must be a text/);
});

test('something that is no sequence never exists, and is not uploaded', async () => {
  using connected = await connectToCluster();
  const { cluster } = connected;
  const refused: [object, RegExp][] = [
    [{ ...SEQUENCE, program: 7 }, /String/],
    [{ ...SEQUENCE, programme: PROGRAM }, /a sequence has no 'programme'/],
    [{ ...SEQUENCE, waveforms: { block: { data: [1.5] } } }, /block/],
    [{ ...SEQUENCE, program: 'wait 100 # µs' }, /ASCII/],
    [{ ...SEQUENCE, waveforms: [] }, /waveforms must be a plain object/],
    [{ ...SEQUENCE, waveforms: { block: { data: [0.5], indx: 0 } } }, /'block' of the waveforms has no 'indx'/],
    [{ ...SEQUENCE, acquisitions: { single: { numBins: 1, num_bins: 1 } } }, /'single' of the acquisitions has no 'num_bins'/],
  ];

  for (const [values, message] of refused) {
    assert.throws(() => new Sequence(values as never), (error) => {
      assert.ok(error instanceof RfqontrolError && error.kind === 'invalid input', String(error));
      assert.match(error.message, message);
      return true;
    });
  }
  await assertRefused(cluster.uploadSequence(QCM_SLOT, SEQUENCER, SEQUENCE as never), 'invalid input', /sequence must be a Sequence/);
});

test('a program that does not assemble is an instrument error', async () => {
  using connected = await connectToCluster();
  const { cluster } = connected;

  const upload = cluster.uploadSequence(QCM_SLOT, SEQUENCER, new Sequence({ program: 'jump @nowhere' }));

  await assertRefused(upload, 'instrument');
});

test('what a cluster does not have is invalid input', async () => {
  using connected = await connectToCluster();
  const { cluster } = connected;

  await assertRefused(cluster.armSequencer(EMPTY_SLOT, SEQUENCER), 'invalid input', /slot 7/);
  await assertRefused(cluster.getAcquisitions(QCM_SLOT, SEQUENCER), 'invalid input');
  await assertRefused(cluster.armSequencer(-1, SEQUENCER), 'invalid input');
  await assertRefused(cluster.armSequencer(QCM_SLOT, '0' as never), 'invalid input');
  await assertRefused(cluster.waitForSequencer(QCM_SLOT, SEQUENCER, 0), 'invalid input', /timeout/);
});

test('a sequencer configuration is updated in part', async () => {
  using connected = await connectToCluster();
  const { cluster } = connected;
  const before = (await cluster.getSequencerConfig(QCM_SLOT, 0)) as any;

  await cluster.updateSequencerConfig(QCM_SLOT, 0, { '/seq_proc/sync_en': true, '/awg/0/nco/freq_hz': 50e6 });

  const after = (await cluster.getSequencerConfig(QCM_SLOT, 0)) as any;
  assert.equal(after.seq_proc.sync_en, true);
  assert.equal(after.awg[0].nco.freq_hz, 50e6);
  assert.deepEqual(after.awg[0].gain_path, before.awg[0].gain_path);
  const wrong = cluster.updateSequencerConfig(QCM_SLOT, 0, { '/awg/0/nco/frequency': 1.0 });
  await assertRefused(wrong, 'invalid input', /has no setting '\/awg\/0\/nco\/frequency'/);
  await assertRefused(cluster.updateSequencerConfig(QCM_SLOT, 0, [1, 2] as never), 'invalid input', /changes must be a plain object/);
});

test('channel maps are set and read back', async () => {
  using connected = await connectToCluster();
  const { cluster } = connected;

  await cluster.setChannelMap(QCM_SLOT, 0, [[0], [1]]);
  assert.deepEqual(await cluster.getChannelMap(QCM_SLOT, 0), [[0], [1]]);
  // An empty map disconnects the sequencer.
  await cluster.setChannelMap(QCM_SLOT, 0, [[], []]);
  assert.deepEqual(await cluster.getChannelMap(QCM_SLOT, 0), [[], []]);
  await cluster.setAcquisitionChannelMap(QRM_SLOT, 0, [[1], [0]]);
  assert.deepEqual(await cluster.getAcquisitionChannelMap(QRM_SLOT, 0), [[1], [0]]);

  await assertRefused(cluster.setChannelMap(QCM_SLOT, 0, [[0]] as never), 'invalid input', /two paths, not of 1/);
  // A module that only plays has no inputs to connect.
  await assertRefused(cluster.getAcquisitionChannelMap(QCM_SLOT, 0), 'invalid input');
});

test('a module parameter is set and read back', async () => {
  using connected = await connectToCluster();
  const { cluster } = connected;

  await cluster.setModuleParameter(QCM_SLOT, 'dac_offset', 1, 0.25);
  assert.equal(await cluster.getModuleParameter(QCM_SLOT, 'dac_offset', 1), 0.25);
  await cluster.setModuleParameter(QRM_SLOT, 'input_gain', 0, 6);
  assert.equal(await cluster.getModuleParameter(QRM_SLOT, 'input_gain', 0), 6);

  await assertRefused(cluster.setModuleParameter(QRM_SLOT, 'input_gain', 0, 6.5), 'invalid input');
  await assertRefused(cluster.getModuleParameter(QCM_SLOT, 'DAC_OFFSET' as never, 0), 'invalid input', /a setting of a module is one of output_attenuation/);
  await assertRefused(cluster.getModuleParameter(QCM_SLOT, 'dac_offset', -1), 'invalid input');
});

test('a scope configuration and the reference source are set', async () => {
  using connected = await connectToCluster();
  const { cluster } = connected;

  const config = await cluster.getScopeConfig(QRM_SLOT);
  await cluster.updateScopeConfig(QRM_SLOT, {});

  assert.ok(Object.keys(config).length > 0);
  assert.deepEqual(await cluster.getScopeConfig(QRM_SLOT), config);
  await assertRefused(cluster.getScopeConfig(QCM_SLOT), 'invalid input');
  await cluster.setReferenceSource(false);
  await cluster.setReferenceSource(true);
  assert.deepEqual((await cluster.getIdentity()).scpiVersion.major > 0, true);
});
