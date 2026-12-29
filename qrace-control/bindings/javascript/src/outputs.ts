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

/** The `output` variables of a program, worked out from what a run of it measured. */

import type { QraceControlOutput } from '../generated/qrace_control/index.js';
import { callLayerAsync, checkCount, checkOptions, checkText } from './arguments.js';
import { type CompileOptions, OPTION_NAMES, writeDevice, writeOptions } from './compile.js';
import type { DeviceConfig } from './documents.js';
import { native } from './native.js';
import { type AcquisitionResult, writeResults } from './results.js';

/** The type an output is declared with, at the number the C ABI has for it. */
const OUTPUT_TYPES = ['bool', 'int', 'uint', 'float', 'angle', 'bit'] as const;

export type OutputType = (typeof OUTPUT_TYPES)[number];

/** What a program was compiled with, and the device it was compiled for. */
export interface OutputOptions extends CompileOptions {
  /** A program with a `durationof` or a `stretch` of its gates needs it. */
  device?: DeviceConfig;
}

/** What one `output` of a program is in each repetition. */
export interface OutputResult {
  readonly kind: OutputType;
  /** The width in bits an int or a uint is declared with, if it is with one. */
  readonly width?: number;
  /** Empty for one value; the size of a register of bits, or the dimensions of an array. */
  readonly shape: readonly number[];
  /**
   * Repetition by repetition; within one, the elements in the order of their indexes, the last
   * index changing first. An int or a uint is a `bigint`.
   */
  readonly values: readonly boolean[] | readonly bigint[] | readonly number[];
}

/**
 * Works out the `output` variables of an OpenQASM 3 program from what a run of it measured.
 * `results` are those of all the clusters that ran the program, and `options` those it was
 * compiled with, its `repetitions` among them.
 */
export async function computeOutputs(
  program: string,
  results: ReadonlyMap<string, AcquisitionResult>,
  options: OutputOptions = {},
): Promise<Map<string, OutputResult>> {
  const text = checkText(program, 'program');
  const written = writeResults(results);
  checkOptions(options, 'options', [...OPTION_NAMES, 'device']);
  const { repetitions = 1, device } = options;
  const count = checkCount(repetitions, 'repetitions');
  using optionsHandle = native.conversionOptionsNew();
  writeOptions(optionsHandle, options);
  writeDevice(optionsHandle, device);
  using outputs = await callLayerAsync(() =>
    native.computeOutputs(text, optionsHandle, written, count),
  );
  return readOutputs(outputs);
}

function readOutputs(outputs: Parameters<typeof native.outputsGet>[0]): Map<string, OutputResult> {
  const read = new Map<string, OutputResult>();
  const count = native.outputsGetCount(outputs);
  for (let index = 0; index < count; index++) {
    const output = native.outputsGet(outputs, index);
    read.set(output.name!, readOutput(output));
  }
  return read;
}

function readOutput(output: QraceControlOutput): OutputResult {
  const kind = OUTPUT_TYPES[output.outputType];
  const { width, shape, bools, integers, floats } = output;
  const values = { bool: bools, bit: bools, int: integers, uint: integers, float: floats, angle: floats };
  return { kind, ...(width !== 0 && { width }), shape, values: values[kind] };
}
