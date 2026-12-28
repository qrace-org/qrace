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

import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import {
  ClusterInstructions,
  compile,
  DeviceConfig,
  HardwareConfig,
  type Input,
  RfqontrolError,
} from '@placeholder/rfqontrol';
import { DEVICE_PATH, HARDWARE_PATH } from './utils/files.mts';
import { compileForCluster, ONE } from './utils/programs.mts';

const device = DeviceConfig.fromFile(DEVICE_PATH);
const hardware = HardwareConfig.fromFile(HARDWARE_PATH);

/** Compiles a program that declares one input and waits for as long as it says. */
async function compileWithInput(declaration: string, delay: string, value: Input) {
  const program = `input ${declaration};\nqubit q;\ndelay[${delay}] q;\nbit c = measure q;`;
  const instructions = await compileForCluster(program, { inputs: { value } });
  return instructions.toJson();
}

test('a program is compiled for each cluster it runs on', async () => {
  const compiled = await compile(ONE, device, hardware, { repetitions: 10 });

  assert.deepEqual([...compiled.clusters.keys()], ['cluster']);
  assert.equal(compiled.generic.size, 0);
});

test('a document is read the same from a file and from a text', () => {
  const json = readFileSync(HARDWARE_PATH, 'utf8');

  assert.equal(DeviceConfig.fromYaml(device.toJson()).toJson(), device.toJson());
  assert.equal(DeviceConfig.fromJson(readFileSync(DEVICE_PATH, 'utf8')).toJson(), device.toJson());
  assert.equal(HardwareConfig.fromJson(json).toJson(), hardware.toJson());
});

test('instructions are read back from the JSON they are written as', async () => {
  const instructions = await compileForCluster(ONE);

  const read = ClusterInstructions.fromJson(instructions.toJson());

  assert.equal(read.toJson(), instructions.toJson());
});

test('an input is given as a number, a bigint, a truth value or a list', async () => {
  const expected = await compileWithInput('int value', 'value * 100ns', 3);

  const others = await Promise.all([
    compileWithInput('int value', 'value * 100ns', 3n),
    compileWithInput('float value', 'value * 100ns', 3),
    compileWithInput('duration value', 'value', 3e-7),
    compileWithInput('bool value', '(1 + 2 * int(value)) * 100ns', true),
    compileWithInput('array[int, 2] value', '(value[0] + value[1]) * 100ns', [1, 2]),
    compileWithInput('array[int, 2, 1] value', '(value[0, 0] + value[1, 0]) * 100ns', [[1], [2]]),
  ]);

  for (const other of others) {
    assert.equal(other, expected);
  }
});

test('an array with a fraction in it may have whole numbers too', async () => {
  const program = 'array[float, 2] value';

  const mixed = await compileWithInput(program, '(value[0] + value[1]) * 100ns', [1, 1.5]);

  assert.equal(mixed, await compileWithInput('float value', 'value * 100ns', 2.5));
});

test('an included file is given as its text', async () => {
  const program = 'include "mine.inc";\nqubit q;\nflip q;\nbit c = measure q;';
  const includes = { 'mine.inc': 'include "stdgates.inc";\ngate flip a { x a; }' };

  const instructions = await compileForCluster(program, { includes });

  const written = 'include "stdgates.inc";\nqubit q;\nx q;\nbit c = measure q;';
  assert.equal(instructions.toJson(), (await compileForCluster(written)).toJson());
});

test('dt is as long as it is told to be', async () => {
  const program = (delay: string) => `qubit q; delay[${delay}] q; bit c = measure q;`;

  const instructions = await compileForCluster(program('100dt'), { timeStep: 4e-9 });

  assert.equal(instructions.toJson(), (await compileForCluster(program('400ns'))).toJson());
});

test('a mistake in a program is an error with where it is', async () => {
  const error = await compile('qubit q;\n\n  ¤', device, hardware).catch((thrown) => thrown);

  assert.ok(error instanceof RfqontrolError);
  assert.equal(error.kind, 'invalid input');
  assert.deepEqual([error.line, error.column], [3, 3]);
});

test('a program of too many operations is refused, and says so', async () => {
  const refused = compile(ONE, device, hardware, { maxOperations: 1 });

  await assert.rejects(refused, (error) => {
    return error instanceof RfqontrolError && error.kind === 'unsupported';
  });
});

test('what cannot be used is refused before the library has it', async () => {
  const refusals: [unknown[], RegExp][] = [
    [[1, device, hardware], /program must be a text/],
    [[ONE, hardware, hardware], /device must be a DeviceConfig/],
    [[ONE, device, '{}'], /hardware must be a HardwareConfig/],
    [[ONE, device, hardware, { shots: 5 }], /options has no 'shots'/],
    [[ONE, device, hardware, { repetitions: 1.5 }], /repetitions must be a whole number/],
    [[ONE, device, hardware, { inputs: { a: '1' } }], /the input 'a' must be a number/],
    [[ONE, device, hardware, { inputs: { a: [[1], [1, 2]] } }], /as long as one another/],
    [[ONE, device, hardware, { inputs: new Map() }], /inputs must be a plain object/],
    [[ONE, device, hardware, { inputs: { a: 2n ** 63n } }], /the input 'a' must be from -2\^63/],
    [[ONE, device, hardware, { inputs: { 'a\0': 1 } }], /the name of an input has a zero byte/],
    [[ONE, device, hardware, { includes: { 'a\0': '' } }], /included file has a zero byte/],
    [[ONE, device, hardware, { repetitions: null }], /repetitions must be a whole number/],
  ];
  for (const [given, message] of refusals) {
    const refused = (compile as (...values: unknown[]) => Promise<unknown>)(...given);

    await assert.rejects(refused, { name: 'RfqontrolError', kind: 'invalid input', message });
  }
  assert.throws(() => DeviceConfig.fromFile('device.txt'), /must end in one of/);
  assert.throws(() => Reflect.construct(DeviceConfig, []), /DeviceConfig.fromFile gives one/);
});

test('a file with a zero byte is refused by its name, and not read up to it', () => {
  const folder = mkdtempSync(join(tmpdir(), 'rfqontrol-'));
  const path = join(folder, 'device.json');
  writeFileSync(path, `${readFileSync(DEVICE_PATH, 'utf8')}\0`);
  try {
    const error = { name: 'RfqontrolError', message: /device.json' has a zero byte/ };
    assert.throws(() => DeviceConfig.fromFile(path), error);
  } finally {
    rmSync(folder, { recursive: true });
  }
});
