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

import type { QraceQuantumCircuit, QraceTheme } from '../generated/qrace/index.js';
import { checkFold, checkNumber, checkOptions, describe, refuse } from './arguments.js';
import { writeCounts } from './counts.js';
import { native } from './native.js';

/** The page a drawing is made for: dark lines on white, or light lines on near black. */
export type Theme = 'light' | 'dark';

/** How a circuit is drawn as text. */
export interface DrawOptions {
  /** The most characters a line has, or -1 for lines as long as the circuit: 80 if left out. */
  fold?: number;
}

/** How a circuit is drawn as SVG. */
export interface SvgOptions {
  /** The most columns of the circuit a row has, or -1 for one row: 25 if left out. */
  fold?: number;
  /** How many times its own size the drawing is shown at. */
  scale?: number;
  theme?: Theme;
}

/** How a circuit is drawn as LaTeX. */
export interface LatexOptions {
  /** The most columns of the circuit a row has, or -1 for one row: 25 if left out. */
  fold?: number;
}

/** How counts are drawn. */
export interface HistogramOptions {
  /** How many times its own size the chart is shown at. */
  scale?: number;
  theme?: Theme;
}

/**
 * What `QuantumCircuit.draw` gives for `'text'`.
 *
 * @internal
 */
export function drawText(circuit: QraceQuantumCircuit, options: DrawOptions): string {
  checkOptions(options, 'options', ['fold']);
  using handle = native.drawOptionsNew();
  if (options.fold !== undefined) {
    native.drawOptionsSetFold(handle, checkFold(options.fold, 'fold'));
  }
  return native.draw(circuit, handle)!;
}

/**
 * What `QuantumCircuit.draw` gives for `'svg'`.
 *
 * @internal
 */
export function drawSvg(circuit: QraceQuantumCircuit, options: SvgOptions): string {
  checkOptions(options, 'options', ['fold', 'scale', 'theme']);
  using handle = native.svgOptionsNew();
  if (options.fold !== undefined) {
    native.svgOptionsSetFold(handle, checkFold(options.fold, 'fold'));
  }
  if (options.scale !== undefined) {
    native.svgOptionsSetScale(handle, checkNumber(options.scale, 'scale'));
  }
  if (options.theme !== undefined) {
    native.svgOptionsSetTheme(handle, getTheme(options.theme));
  }
  return native.drawSvg(circuit, handle)!;
}

/**
 * What `QuantumCircuit.draw` gives for `'latex'`.
 *
 * @internal
 */
export function drawLatex(circuit: QraceQuantumCircuit, options: LatexOptions): string {
  checkOptions(options, 'options', ['fold']);
  using handle = native.latexOptionsNew();
  if (options.fold !== undefined) {
    native.latexOptionsSetFold(handle, checkFold(options.fold, 'fold'));
  }
  return native.drawLatex(circuit, handle)!;
}

/** Counts as the text of an SVG chart: a bar for each key, as high as its count. */
export function drawHistogramSvg(
  counts: ReadonlyMap<string, number | bigint>,
  options: HistogramOptions = {},
): string {
  checkOptions(options, 'options', ['scale', 'theme']);
  using countsHandle = writeCounts(counts);
  using handle = native.histogramOptionsNew();
  if (options.scale !== undefined) {
    native.histogramOptionsSetScale(handle, checkNumber(options.scale, 'scale'));
  }
  if (options.theme !== undefined) {
    native.histogramOptionsSetTheme(handle, getTheme(options.theme));
  }
  return native.drawHistogramSvg(countsHandle, handle)!;
}

function getTheme(theme: Theme): QraceTheme {
  switch (theme) {
    case 'light':
      return native.QraceTheme.LIGHT;
    case 'dark':
      return native.QraceTheme.DARK;
    default:
      throw refuse(`theme must be 'light' or 'dark', not ${describe(theme)}`);
  }
}
