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

import assert from 'node:assert/strict';
import { readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import {
  analyse,
  DeviceConfig,
  HardwareConfig,
  Limits,
  NodeConfig,
  readDataset,
  TunerError,
  SpiConfig,
} from '@qrace/tuner';
import { RECORDED } from './utils/two-transmons.mts';

test('each configuration reads its file, and what it writes', () => {
  const device = DeviceConfig.fromFile('device_config.toml').toJson();
  const node = NodeConfig.fromFile('node_config.toml').toJson();
  const hardware = HardwareConfig.fromFile('hardware.json').toJson();
  const spi = SpiConfig.fromFile('spi_config.toml').toJson();
  const limits = Limits.fromFile('limits.toml').toJson();

  assert.equal(DeviceConfig.fromJson(device).toJson(), device);
  assert.equal(NodeConfig.fromJson(node).toJson(), node);
  assert.equal(HardwareConfig.fromJson(hardware).toJson(), hardware);
  assert.equal(SpiConfig.fromJson(spi).toJson(), spi);
  assert.equal(Limits.fromJson(limits).toJson(), limits);
});

test('a configuration with a mistake is refused, saying what it is', () => {
  assert.throws(() => DeviceConfig.fromToml("[device]\nnme = 'chip'"), {
    name: 'TunerError',
    kind: 'invalid input',
    message: /nme/,
  });
});

test('a file that is missing, or whose name says no format, is refused', () => {
  assert.throws(() => DeviceConfig.fromFile('missing.toml'), { code: 'ENOENT' });
  assert.throws(() => DeviceConfig.fromFile('device_config.txt'), { kind: 'invalid input' });
});

test('a file may start with a byte order mark', () => {
  const path = join(tmpdir(), `spi-config-${process.pid}.toml`);
  writeFileSync(path, `\uFEFF${readFileSync('spi_config.toml', 'utf8')}`);
  try {
    assert.equal(SpiConfig.fromFile(path).toJson(), SpiConfig.fromFile('spi_config.toml').toJson());
  } finally {
    rmSync(path);
  }
});

test('a text that is none, and a configuration made with new, are refused by name', () => {
  assert.throws(() => DeviceConfig.fromToml(3 as never), { kind: 'invalid input', message: /text/ });
  assert.throws(() => Reflect.construct(DeviceConfig, []), TunerError);
});

test('a recorded dataset is read, and analysed', async () => {
  const dataset = await readDataset(RECORDED);

  assert.notEqual(dataset.variables.size, 0);
  for (const { shape, values } of dataset.variables.values()) {
    assert.equal(values.length, shape.reduce((product, length) => product * length, 1));
  }
  assert.equal(typeof dataset.attributes, 'object');
  const fits = await analyse('resonator_spectroscopy', RECORDED, 'q06');
  assert.ok(fits.get('frequency')!.value > 6e9);
});

test('a dataset that is not there is refused', async () => {
  await assert.rejects(readDataset('missing'), { kind: 'io' });
});
