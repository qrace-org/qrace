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
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { QuantumCircuit, drawHistogramSvg } from '@placeholder/alqontrol';

import { newBellPair } from './utils/circuits.mts';

const COUNTS = new Map([
  ['00', 60],
  ['11', 40],
]);

test('a circuit is drawn as text unless told otherwise', async () => {
  const circuit = newBellPair();

  const drawing = await circuit.draw();

  assert.match(drawing, /^q_0: ┤ H ├──■──┤M├───$/m);
  assert.equal(await circuit.draw('text'), drawing);
});

test('a long circuit is folded, or not', async () => {
  const circuit = new QuantumCircuit(1);
  for (let gate = 0; gate < 40; gate++) {
    circuit.h(0);
  }

  const folded = await circuit.draw('text', { fold: 40 });
  const inOneLine = await circuit.draw('text', { fold: -1 });

  assert.ok(folded.split('\n').every((line) => line.length <= 40));
  assert.equal(inOneLine.trimEnd().split('\n').length, 3);
});

test('a circuit is drawn as SVG, in a size and for a page', async () => {
  const circuit = newBellPair();

  const svg = await circuit.draw('svg');
  const dark = await circuit.draw('svg', { theme: 'dark' });
  const large = await circuit.draw('svg', { scale: 2 });

  assert.match(svg, /^<svg /);
  assert.notEqual(dark, svg);
  assert.equal(getWidth(large), 2 * getWidth(svg));
});

test('counts are drawn as SVG', async () => {
  const svg = await drawHistogramSvg(COUNTS);
  const large = await drawHistogramSvg(COUNTS, { scale: 2, theme: 'dark' });

  assert.match(svg, /^<svg /);
  assert.equal(getWidth(large), 2 * getWidth(svg));
});

test('a kind of drawing or a theme there is none of is refused', async () => {
  const circuit = newBellPair();

  // @ts-expect-error: TypeScript refuses it too.
  await assert.rejects(circuit.draw('latex'), /as 'text' or 'svg', not as 'latex'/);
  // @ts-expect-error: TypeScript refuses it too.
  await assert.rejects(drawHistogramSvg(COUNTS, { theme: 'blue' }), /'light' or 'dark'/);
});

function getWidth(svg: string): number {
  return Number(/width="([\d.]+)"/.exec(svg)?.[1]);
}
