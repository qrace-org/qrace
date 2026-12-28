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

/** The twin: a chip and a wiring made of values, and a twin of several clusters. */

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { Cluster, RfqontrolError } from '@placeholder/rfqontrol';
import {
  Chip,
  type ChipValues,
  Twin,
  Wiring,
  type WiringValues,
} from '@placeholder/rfqontrol/twin';
import { CHIP_PATH, WIRING_PATH } from './utils/files.mts';

const TRANSMON = {
  frequency: 4.8e9,
  anharmonicity: -230e6,
  rabiFrequency: 25e6,
  t1: 60e-6,
  t2: 50e-6,
};
const RESONATOR = {
  frequency: 6.5e9,
  dispersiveShift: -1e6,
  bareFrequency: 6.502e9,
  criticalAmplitude: 0.5,
  internalQuality: 1e6,
  couplingQuality: 2e4,
};
const COUPLER = {
  transmons: ['q0', 'q1'],
  maxFrequency: 7.3e9,
  anharmonicity: -75e6,
  couplings: [77e6, 80e6],
  fluxPerAmplitude: 0.25,
} as const;
const CHIP: ChipValues = {
  transmons: { q0: TRANSMON, q1: { ...TRANSMON, frequency: 5.1e9, phaseDirection: 'ahead' } },
  resonators: { q0: RESONATOR, q1: { ...RESONATOR, frequency: 6.7e9 } },
  couplers: { q0_q1: COUPLER },
  noiseSeed: 7,
};
const READOUT = { component: 'cluster', slot: 4, index: 0 };
const WIRING: WiringValues = {
  drives: { q0: { component: 'cluster', slot: 2, index: 0 }, q1: { component: 'cluster', slot: 2, index: 1 } },
  feedlines: [{ transmons: ['q0', 'q1'], source: { ...READOUT, gain: -20 }, sink: READOUT }],
};
const QRM_SLOT = 4;

test('a chip made of values has what it was given, and what was left out', () => {
  const chip = new Chip(CHIP);

  assert.deepEqual(Object.keys(chip.transmons), ['q0', 'q1']);
  assert.equal(chip.transmons.q1!.frequency, 5.1e9);
  assert.equal(chip.transmons.q1!.phaseDirection, 'ahead');
  assert.equal(chip.transmons.q0!.phaseDirection, 'behind');
  assert.equal(chip.transmons.q0!.residualPopulation, 0);
  assert.deepEqual(chip.resonators.q0, RESONATOR);
  assert.deepEqual(chip.couplers.q0_q1!.couplings, [77e6, 80e6]);
  assert.equal(chip.couplers.q0_q1!.asymmetry, 0);
  assert.equal(chip.couplers.q0_q1!.t1, undefined);
  assert.equal(chip.noiseSeed, 7n);
});

test('a wiring made of values has what it was given, and what was left out', () => {
  const biases = { q0_q1: { component: 'spi', module: 4, dac: 1 } };
  const fluxes = { q0_q1: { port: { component: 'cluster', slot: 6, index: 0 } } };
  const crosstalk = [{ line: 'q0', transmon: 'q1', gain: 0.01 }];
  const wiring = new Wiring({ ...WIRING, biases, fluxes, crosstalk, synq: ['cluster', 'readout'] });

  assert.deepEqual(wiring.drives.q1, { component: 'cluster', slot: 2, index: 1, gain: 0 });
  assert.equal(wiring.feedlines[0]!.source.gain, -20);
  assert.equal(wiring.feedlines[0]!.delay, 0);
  assert.deepEqual(wiring.biases, biases);
  assert.equal(wiring.fluxes.q0_q1!.port.slot, 6);
  assert.equal(wiring.fluxes.q0_q1!.mixerFrequency, undefined);
  assert.deepEqual(wiring.crosstalk, [{ ...crosstalk[0], phase: 0 }]);
  assert.deepEqual(wiring.synq, ['cluster', 'readout']);
});

test('a value given as undefined is as one left out', () => {
  const noTransmon = { phaseDirection: undefined, residualPopulation: undefined, frequencyDrift: undefined };
  const noCoupler = {
    asymmetry: undefined,
    directCoupling: undefined,
    t1: undefined,
    t2: undefined,
    fluxOffset: undefined,
    fluxPerCurrent: undefined,
  };
  const withUndefined = {
    transmons: { q0: { ...TRANSMON, ...noTransmon }, q1: CHIP.transmons.q1 },
    resonators: CHIP.resonators,
    couplers: { q0_q1: { ...COUPLER, ...noCoupler } },
    staticZz: undefined,
    noiseSeed: 7,
    fluxPhaseBins: undefined,
  };
  const port = { component: 'cluster', slot: 6, index: 0, gain: undefined };
  const wiringWithUndefined = {
    drives: { q0: { ...WIRING.drives.q0, gain: undefined }, q1: WIRING.drives.q1 },
    feedlines: [{ ...WIRING.feedlines[0], noise: undefined, delay: undefined }],
    fluxes: { q0_q1: { port, mixerFrequency: undefined } },
    biases: { q0_q1: { component: 'spi', module: 4, dac: 1, resistance: undefined } },
    crosstalk: [{ line: 'q0', transmon: 'q1', gain: 0.01, phase: undefined }],
    synq: undefined,
  };
  const fluxes = { q0_q1: { port: { component: 'cluster', slot: 6, index: 0 } } };
  const biases = { q0_q1: { component: 'spi', module: 4, dac: 1 } };
  const crosstalk = [{ line: 'q0', transmon: 'q1', gain: 0.01 }];

  const chip = new Chip(withUndefined as never);
  const wiring = new Wiring(wiringWithUndefined as never);

  assert.equal(chip.toJson(), new Chip(CHIP).toJson());
  assert.equal(wiring.toJson(), new Wiring({ ...WIRING, fluxes, biases, crosstalk }).toJson());
});

test('a chip and a wiring made of the values of those read are the same', () => {
  const [chip, wiring] = [Chip.fromFile(CHIP_PATH), Wiring.fromFile(WIRING_PATH)];

  const { transmons, resonators, couplers, staticZz, noiseSeed, fluxPhaseBins } = chip;
  const { drives, feedlines, fluxes, biases, crosstalk, synq } = wiring;
  const chipCopy = new Chip({ transmons, resonators, couplers, staticZz, noiseSeed, fluxPhaseBins });
  const wiringCopy = new Wiring({ drives, feedlines, fluxes, biases, crosstalk, synq });

  assert.equal(chipCopy.toJson(), chip.toJson());
  assert.equal(wiringCopy.toJson(), wiring.toJson());
  assert.equal(Chip.fromJson(chip.toJson()).toJson(), chip.toJson());
  assert.equal(Wiring.fromJson(wiring.toJson()).toJson(), wiring.toJson());
});

test('a chip or a wiring with a wrong value, type or name is never made', () => {
  const slow = { ...TRANSMON, t2: 1 };
  const refused: [() => unknown, RegExp][] = [
    [() => new Chip({ ...CHIP, transmons: { q0: slow } }), /t2/],
    [() => new Chip({ ...CHIP, transmons: { q0: { ...TRANSMON, t1: '60e-6' } } } as never), /f64/],
    [() => new Chip({ ...CHIP, transmons: { q0: { ...TRANSMON, T1: 1 } } } as never), /'q0' has no 'T1'/],
    [() => new Chip({ ...CHIP, qubits: {} } as never), /a chip has no 'qubits'/],
    [() => new Chip('chip.toml' as never), /a chip must be a plain object/],
    [() => new Wiring({ ...WIRING, feedlines: 'q0' } as never), /feedlines must be a list/],
    [() => new Wiring({ ...WIRING, drives: { q0: { ...READOUT, port: 1 } } } as never), /no 'port'/],
  ];

  for (const [make, message] of refused) {
    assert.throws(make, (error) => {
      assert.ok(error instanceof RfqontrolError, String(error));
      assert.equal(error.kind, 'invalid input');
      assert.match(error.message, message);
      return true;
    }, String(message));
  }
});

test('a twin of two clusters listens on each', async () => {
  const feedlines = WIRING.feedlines.map((line) => ({
    ...line,
    source: { ...line.source, component: 'readout' },
    sink: { ...line.sink, component: 'readout' },
  }));
  const wiring = new Wiring({ ...WIRING, feedlines, synq: ['cluster', 'readout'] });
  const { couplers: _, ...uncoupled } = CHIP;

  using twin = await Twin.start(new Chip(uncoupled), wiring, { otherClusters: { readout: {} } });
  using cluster = await Cluster.connect(twin.clusterAddress);
  using readout = await Cluster.connect(twin.otherClusterAddresses.get('readout')!);

  assert.deepEqual([...twin.otherClusterAddresses.keys()], ['readout']);
  assert.ok(!(await cluster.getModules()).has(QRM_SLOT));
  assert.ok((await readout.getModules()).has(QRM_SLOT));
});

test('a twin answers the identity it is told to', async () => {
  const idn = 'Qblox,Cluster MM,00015_2320_004,fwVersion=0.11.1';
  using twin = await Twin.start(Chip.fromFile(CHIP_PATH), Wiring.fromFile(WIRING_PATH), { idn });
  using cluster = await Cluster.connect(twin.clusterAddress);

  assert.equal((await cluster.getIdentity()).serial, '00015_2320_004');
});

test('a further cluster with a name or a value it does not have is refused', async () => {
  const [chip, wiring] = [Chip.fromFile(CHIP_PATH), Wiring.fromFile(WIRING_PATH)];
  const refused: [object, RegExp][] = [
    [{ otherClusters: { readout: { slot: 2 } } }, /the cluster 'readout' has no 'slot'/],
    [{ otherClusters: { readout: { port: -1 } } }, /port must be a whole number/],
    [{ otherClusters: [] }, /otherClusters must be a plain object/],
  ];

  for (const [options, message] of refused) {
    await assert.rejects(Twin.start(chip, wiring, options as never), message);
  }
});
