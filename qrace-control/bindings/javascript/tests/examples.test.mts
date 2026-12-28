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

/** Runs a program as it is written, in the folder of a user, and gives what it prints. */
function runExample(code: string): string {
  const options = { cwd: folder, encoding: 'utf8' } as const;
  writeFileSync(join(folder, 'example.mjs'), code);
  return execFileSync(process.execPath, ['example.mjs'], options);
}
