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

import type { QraceTunerDataset, QraceTunerVariable } from '../generated/qrace_tuner/index.js';
import { checkText } from './arguments.js';
import { native } from './native.js';

/** A complex number: a point of the IQ plane, of which `re` is I and `im` is Q. */
export interface Complex {
  readonly re: number;
  readonly im: number;
}

/** What more is known of something measured, by name, as it was read from JSON. */
export type Attributes = Record<string, unknown>;

/** What a sweep steps through. */
export interface Axis {
  readonly values: number[];
  readonly attributes: Attributes;
}

/**
 * What was measured over the axes it names, of which `shape` has the lengths. The last axis varies fastest in its
 * values, which are complex for I and Q: `isComplex` says so.
 */
export type Variable = {
  readonly axes: string[];
  readonly shape: number[];
  readonly attributes: Attributes;
} & (
  | { readonly isComplex: true; readonly values: Complex[] }
  | { readonly isComplex: false; readonly values: number[] }
);

/** What a node measured, by name, and in `attributes` what it was run with. */
export interface Dataset {
  readonly axes: Map<string, Axis>;
  readonly variables: Map<string, Variable>;
  readonly attributes: Attributes;
}

/** Reads the dataset that a session with an output recorded in a folder. */
export async function readDataset(folder: string): Promise<Dataset> {
  using handle = await native.datasetRead(checkText(folder, 'folder'));
  return copyDataset(handle);
}

/**
 * Copies a dataset out of the library.
 *
 * @internal
 */
export function copyDataset(handle: QraceTunerDataset): Dataset {
  const axes = copyAxes(handle);
  return {
    axes,
    variables: copyVariables(handle, axes),
    attributes: JSON.parse(native.datasetGetAttributes(handle)!),
  };
}

function copyAxes(handle: QraceTunerDataset): Map<string, Axis> {
  const axes = new Map<string, Axis>();
  const count = native.datasetGetAxisCount(handle);
  for (let index = 0; index < count; index++) {
    const { name, values, attributes } = native.datasetGetAxis(handle, index);
    axes.set(name!, { values, attributes: JSON.parse(attributes!) });
  }
  return axes;
}

function copyVariables(handle: QraceTunerDataset, axes: Map<string, Axis>): Map<string, Variable> {
  const variables = new Map<string, Variable>();
  const count = native.datasetGetVariableCount(handle);
  for (let index = 0; index < count; index++) {
    const variable = native.datasetGetVariable(handle, index);
    variables.set(variable.name!, copyVariable(variable, axes));
  }
  return variables;
}

function copyVariable(variable: QraceTunerVariable, axes: Map<string, Axis>): Variable {
  const names = variable.axes.map((name) => name!);
  const measured = {
    axes: names,
    shape: names.map((name) => axes.get(name)!.values.length),
    attributes: JSON.parse(variable.attributes!),
  };
  if (variable.imaginary.length === 0) {
    return { ...measured, isComplex: false, values: variable.real };
  }
  return { ...measured, isComplex: true, values: joinParts(variable.real, variable.imaginary) };
}

function joinParts(real: number[], imaginary: number[]): Complex[] {
  return real.map((re, index) => ({ re, im: imaginary[index]! }));
}
