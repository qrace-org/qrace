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
import { execFileSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { getDataPath, startCluster, startEmulator } from './utils/emulator.mts';

/** The pages with examples in JavaScript, from the top of the repository. */
const PAGES = ['docs/src/reference/javascript.md', 'bindings/javascript/README.md'];
const REPOSITORY = new URL('../../../', import.meta.url);
/** The files that the examples read. */
const DATA = new URL('crates/twin/twin/examples/data/', REPOSITORY);
const PACKAGE = new URL('../', import.meta.url);

const folder = newProject();
after(() => rmSync(folder, { recursive: true }));

for (const page of PAGES) {
  for (const { line, code } of readExamples(page)) {
    test(`the example at ${page}:${line} runs by itself`, () => {
      assert.notEqual(runExample(code), '', 'an example prints what it shows');
    });
  }
}

test('the examples that use a cluster run on the emulator', async () => {
  using cluster = await startCluster();
  const files = ['gates.json', 'hardware_config.json', 'device_config.yaml'].map(getDataPath);
  assert.match(runExampleFile('run_schedule', cluster.address, ...files), /^q0: \[/m);

  using bare = await startEmulator('qblox', '--port', '0');
  const printed = runExampleFile('run_sequence', bare.address, '4', '0', getDataPath('sequence.json'));
  assert.match(printed, /Sequencer 0 in slot 4: STOPPED/);
});

test('the example that sets a rack runs on the emulator', async () => {
  using rack = await startEmulator('spirack', '--module', '2=s4g');

  const printed = runExampleFile('set_spi_rack', rack.address, '2', 'S4g', '0', '1.5e-3');

  assert.match(printed, /dac 0 of module 2: 0 A -> 0\.001(5|4999)/);
});

test('the example that uses a rack and a cluster runs on the emulator', async () => {
  using rack = await startEmulator('spirack', '--module', '2=s4g');
  using cluster = await startCluster('2=qcm-rf', '4=qrm-rf', '6=qcm');
  const names = ['two_qubits.qasm', 'two_qubits_device_config.json', 'two_qubits_hardware_config.json'];

  const printed = runExampleFile('run_two_qubits', cluster.address, rack.address, '2', ...names.map(getDataPath), '1.5e-3');

  assert.match(printed, /1024 shots/);
});

/** A folder as a user has it: the files of a chip, and the package among its modules. */
function newProject(): string {
  const project = mkdtempSync(join(tmpdir(), 'rfqontrol-'));
  cpSync(DATA, project, { recursive: true });
  writeFileSync(join(project, 'package.json'), '{ "private": true }\n');
  const scope = join(project, 'node_modules', '@placeholder');
  mkdirSync(scope, { recursive: true });
  symlinkSync(fileURLToPath(PACKAGE), join(scope, 'rfqontrol'));
  return project;
}

/** The code of each block of JavaScript on a page, with the line of the page it starts at. */
function readExamples(page: string): { line: number; code: string }[] {
  const text = readFileSync(new URL(page, REPOSITORY), 'utf8');
  const examples = [];
  for (const block of text.matchAll(/^```js\n(.*?)^```$/gms)) {
    const line = text.slice(0, block.index).split('\n').length + 1;
    examples.push({ line, code: block[1]! });
  }
  if (examples.length === 0) {
    throw new Error(`${page} has no example in JavaScript`);
  }
  return examples;
}

/** Runs a file of `examples` in the folder of a user, and gives what it prints. */
function runExampleFile(name: string, ...given: string[]): string {
  cpSync(new URL(`examples/${name}.mjs`, PACKAGE), join(folder, `${name}.mjs`));
  return execFileSync(process.execPath, [`${name}.mjs`, ...given], { cwd: folder, encoding: 'utf8' });
}

/** Runs a program as it is written, in the folder of a user, and gives what it prints. */
function runExample(code: string): string {
  const options = { cwd: folder, encoding: 'utf8' } as const;
  writeFileSync(join(folder, 'example.mjs'), code);
  return execFileSync(process.execPath, ['example.mjs'], options);
}
