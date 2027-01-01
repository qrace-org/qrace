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

import type {
  QraceHistogramOptions,
  QraceQuantumCircuit,
  QraceTheme,
} from '../generated/qrace/index.js';
import {
  checkBoolean,
  checkFold,
  checkNumber,
  checkOptions,
  checkText,
  describe,
  refuse,
} from './arguments.js';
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
  /** The most units a row is wide, before the drawing is scaled: as wide as its columns if left out. */
  width?: number;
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
  /** Whether a bar is as high as the part of the shots that had its key, and not as their count. */
  shouldShowProbabilities?: boolean;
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
  checkOptions(options, 'options', ['fold', 'width', 'scale', 'theme']);
  using handle = native.svgOptionsNew();
  if (options.fold !== undefined) {
    native.svgOptionsSetFold(handle, checkFold(options.fold, 'fold'));
  }
  if (options.width !== undefined) {
    native.svgOptionsSetWidth(handle, checkNumber(options.width, 'width'));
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
  using handle = makeHistogramOptions(options);
  using countsHandle = writeCounts(counts);
  return native.drawHistogramSvg(countsHandle, handle)!;
}

/**
 * The counts of 1 to 4 runs as one such chart, to compare them: each key has a bar of each run. `runs` has the counts
 * of each run by its name.
 */
export function drawHistogramOfRunsSvg(
  runs: ReadonlyMap<string, ReadonlyMap<string, number | bigint>>,
  options: HistogramOptions = {},
): string {
  if (!(runs instanceof Map)) {
    throw refuse(`runs must be a Map of names to counts, not ${describe(runs)}`);
  }
  using handle = makeHistogramOptions(options);
  using runsHandle = native.histogramRunsNew();
  for (const [name, counts] of runs) {
    using countsHandle = writeCounts(counts);
    native.histogramRunsAdd(runsHandle, checkText(name, 'name'), countsHandle);
  }
  return native.drawHistogramOfRunsSvg(runsHandle, handle)!;
}

function makeHistogramOptions(options: HistogramOptions): QraceHistogramOptions {
  checkOptions(options, 'options', ['scale', 'theme', 'shouldShowProbabilities']);
  const handle = native.histogramOptionsNew();
  if (options.scale !== undefined) {
    native.histogramOptionsSetScale(handle, checkNumber(options.scale, 'scale'));
  }
  if (options.theme !== undefined) {
    native.histogramOptionsSetTheme(handle, getTheme(options.theme));
  }
  if (options.shouldShowProbabilities !== undefined) {
    const shouldShow = checkBoolean(options.shouldShowProbabilities, 'shouldShowProbabilities');
    native.histogramOptionsSetShouldShowProbabilities(handle, shouldShow);
  }
  return handle;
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
