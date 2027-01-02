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
import { test } from 'node:test';

import { QuantumCircuit, drawHistogramOfRunsSvg, drawHistogramSvg } from 'qrace';

import { newBellPair } from './utils/circuits.mts';

const COUNTS = new Map([
  ['00', 60],
  ['11', 40],
]);

test('a circuit is drawn as text unless told otherwise', () => {
  const circuit = newBellPair();

  const drawing = circuit.draw();

  assert.match(drawing, /^q_0: ┤ H ├──■──┤M├───$/m);
  assert.equal(circuit.draw('text'), drawing);
});

test('the kind of drawing can be chosen while the program runs', () => {
  const circuit = newBellPair();
  const outputs: ('text' | 'svg' | 'latex')[] = ['text', 'svg', 'latex'];

  const drawings = outputs.map((output) => circuit.draw(output, { fold: 10 }));

  assert.deepEqual(drawings, [
    circuit.draw('text', { fold: 10 }),
    circuit.draw('svg', { fold: 10 }),
    circuit.draw('latex', { fold: 10 }),
  ]);
});

test('a long circuit is folded, or not', () => {
  const circuit = new QuantumCircuit(1);
  for (let gate = 0; gate < 40; gate++) {
    circuit.h(0);
  }

  const folded = circuit.draw('text', { fold: 40 });
  const inOneLine = circuit.draw('text', { fold: -1 });

  assert.ok(folded.split('\n').every((line) => line.length <= 40));
  assert.equal(inOneLine.trimEnd().split('\n').length, 3);
});

test('a notebook shows a circuit as SVG', () => {
  const circuit = newBellPair();

  const display = Reflect.get(circuit, Symbol.for('Jupyter.display'));

  assert.deepEqual(display.call(circuit), {
    'image/svg+xml': circuit.draw('svg'),
    'text/plain': circuit.draw(),
  });
});

test('a circuit is drawn as SVG, in a size and for a page', () => {
  const circuit = newBellPair();

  const svg = circuit.draw('svg');
  const dark = circuit.draw('svg', { theme: 'dark' });
  const large = circuit.draw('svg', { scale: 2 });

  assert.match(svg, /^<svg /);
  assert.notEqual(dark, svg);
  assert.equal(getWidth(large), 2 * getWidth(svg));
});

test('a circuit is drawn as LaTeX, in rows of as many columns as asked for', () => {
  const circuit = newBellPair();

  const latex = circuit.draw('latex');
  const folded = circuit.draw('latex', { fold: 2 });
  const inOneRow = circuit.draw('latex', { fold: -1 });

  assert.match(latex, /\\documentclass/);
  assert.equal(countRows(latex), 1);
  assert.equal(countRows(folded), 2);
  assert.equal(inOneRow, latex);
});

test('counts are drawn as SVG', () => {
  const svg = drawHistogramSvg(COUNTS);
  const large = drawHistogramSvg(COUNTS, { scale: 2, theme: 'dark' });

  assert.match(svg, /^<svg /);
  assert.equal(getWidth(large), 2 * getWidth(svg));
});

test('runs are drawn side by side', () => {
  const noisy = new Map([
    ['00', 50],
    ['01', 20],
    ['11', 30],
  ]);
  const runs = new Map([
    ['ideal', COUNTS],
    ['noisy', noisy],
  ]);

  const svg = drawHistogramOfRunsSvg(runs, { shouldShowProbabilities: true });

  assert.match(svg, /<title>noisy, 01: 0.200<\/title>/);
  assert.throws(() => drawHistogramOfRunsSvg(new Map()), /1 to 4 runs/);
});

test('a kind of drawing or a theme there is none of is refused', () => {
  const circuit = newBellPair();

  // @ts-expect-error: TypeScript refuses it too.
  assert.throws(() => circuit.draw('mpl'), /as 'text', 'svg' or 'latex', not as 'mpl'/);
  // @ts-expect-error: TypeScript refuses it too.
  assert.throws(() => circuit.draw('latex', { scale: 2 }), /options has no 'scale', only fold/);
  // @ts-expect-error: TypeScript refuses it too.
  assert.throws(() => drawHistogramSvg(COUNTS, { theme: 'blue' }), /'light' or 'dark'/);
});

function countRows(latex: string): number {
  return latex.split('\\begin{quantikz}').length - 1;
}

function getWidth(svg: string): number {
  return Number(/width="([\d.]+)"/.exec(svg)?.[1]);
}
