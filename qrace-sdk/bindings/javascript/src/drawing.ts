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

import type { AlqQuantumCircuit, AlqTheme } from '../generated/alqontrol/index.js';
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

/** How counts are drawn. */
export interface HistogramOptions {
  /** How many times its own size the chart is shown at. */
  scale?: number;
  theme?: Theme;
}

/** What `QuantumCircuit.draw` gives for `'text'`. */
export async function drawText(circuit: AlqQuantumCircuit, options: DrawOptions): Promise<string> {
  using handle = native.drawOptionsNew();
  if (options.fold !== undefined) {
    native.drawOptionsSetFold(handle, options.fold);
  }
  const drawing = await native.draw(circuit, handle);
  return drawing!;
}

/** What `QuantumCircuit.draw` gives for `'svg'`. */
export async function drawSvg(circuit: AlqQuantumCircuit, options: SvgOptions): Promise<string> {
  using handle = native.svgOptionsNew();
  if (options.fold !== undefined) {
    native.svgOptionsSetFold(handle, options.fold);
  }
  if (options.scale !== undefined) {
    native.svgOptionsSetScale(handle, options.scale);
  }
  if (options.theme !== undefined) {
    native.svgOptionsSetTheme(handle, getTheme(options.theme));
  }
  const svg = await native.drawSvg(circuit, handle);
  return svg!;
}

/** Counts as the text of an SVG chart: a bar for each key, as high as its count. */
export async function drawHistogramSvg(
  counts: ReadonlyMap<string, number>,
  options: HistogramOptions = {},
): Promise<string> {
  using countsHandle = writeCounts(counts);
  using handle = native.histogramOptionsNew();
  if (options.scale !== undefined) {
    native.histogramOptionsSetScale(handle, options.scale);
  }
  if (options.theme !== undefined) {
    native.histogramOptionsSetTheme(handle, getTheme(options.theme));
  }
  const svg = await native.drawHistogramSvg(countsHandle, handle);
  return svg!;
}

function getTheme(theme: Theme): AlqTheme {
  switch (theme) {
    case 'light':
      return native.AlqTheme.LIGHT;
    case 'dark':
      return native.AlqTheme.DARK;
    default:
      throw new TypeError(`a theme is 'light' or 'dark', not '${theme}'`);
  }
}
