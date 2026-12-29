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
  QraceControlCompiledInstructions,
  QraceControlConversionOptions,
} from '../generated/qrace_control/index.js';
import {
  checkCount,
  checkInstance,
  checkInteger,
  checkNumber,
  checkOptions,
  checkPlainObject,
  checkText,
  describe,
  refuse,
} from './arguments.js';
import {
  ClusterInstructions,
  type CompiledInstructions,
  DeviceConfig,
  HardwareConfig,
} from './documents.js';
import { native } from './native.js';
import { findLoopStrategy, type LoopStrategy } from './operations/control.js';
import { Schedule, TimedSchedule } from './schedule.js';

/**
 * The names `CompileOptions` has.
 *
 * @internal
 */
export const OPTION_NAMES = [
  'repetitions',
  'inputs',
  'includes',
  'timeStep',
  'loopStrategy',
  'maxOperations',
];
const CONVERT_NAMES = [...OPTION_NAMES, 'device'];

/** The value of an `input` of a program. An array has a list in it for each dimension after one. */
export type Input = number | bigint | boolean | readonly Input[];

/** How a program is compiled. */
export interface CompileOptions {
  /** How many times the program is run: once if left out. */
  repetitions?: number;
  /**
   * The value of each `input` of the program, by name. A whole number past 2^53 is a `bigint`,
   * and a duration is in seconds.
   */
  inputs?: Record<string, Input>;
  /** The text of each file the program includes, by the name it is included as. */
  includes?: Record<string, string>;
  /** How long `1dt` is, in seconds. */
  timeStep?: number;
  /**
   * `unrolled` writes every loop out. Left out, a `for` over a range that the instrument can
   * step is run as its loop.
   */
  loopStrategy?: LoopStrategy;
  /** The most operations the program may come to. There is no limit if left out. */
  maxOperations?: number;
}

/**
 * Compiles an OpenQASM 3 program for a chip and the clusters that are wired to it. What it gives
 * is run with `Cluster.prepare` and `Cluster.start`.
 */
export async function compile(
  program: string,
  device: DeviceConfig,
  hardware: HardwareConfig,
  options: CompileOptions = {},
): Promise<CompiledInstructions> {
  const text = checkText(program, 'program');
  const deviceHandle = checkInstance(device, DeviceConfig, 'device').handle;
  const hardwareHandle = checkInstance(hardware, HardwareConfig, 'hardware').handle;
  checkOptions(options, 'options', OPTION_NAMES);
  const { repetitions = 1 } = options;
  const count = checkCount(repetitions, 'repetitions');
  using optionsHandle = native.conversionOptionsNew();
  writeOptions(optionsHandle, options);
  using compiled = await native.compile(
    text,
    deviceHandle,
    hardwareHandle,
    count,
    optionsHandle,
  );
  return { clusters: readClusters(compiled), generic: readGeneric(compiled) };
}

/** How a program is converted to a schedule: as it is compiled, and for which device. */
export interface ConvertOptions extends CompileOptions {
  /** A program with a `durationof` or a `stretch` of its gates needs it. */
  device?: DeviceConfig;
}

/** Converts an OpenQASM 3 program to a schedule of gates, which `compileToDevice` takes. */
export async function convertToSchedule(
  program: string,
  options: ConvertOptions = {},
): Promise<Schedule> {
  const text = checkText(program, 'program');
  checkOptions(options, 'options', CONVERT_NAMES);
  const { repetitions } = options;
  const count = repetitions === undefined ? undefined : checkCount(repetitions, 'repetitions');
  using optionsHandle = native.conversionOptionsNew();
  writeOptions(optionsHandle, options);
  writeDevice(optionsHandle, options.device);
  const schedule = new Schedule(await native.convertToSchedule(text, optionsHandle));
  return count === undefined ? schedule : schedule.withRepetitions(count);
}

/** Compiles a timed schedule for the clusters of a hardware configuration, as `compile` does a program. */
export async function compileTimedSchedule(
  schedule: TimedSchedule,
  hardware: HardwareConfig,
): Promise<CompiledInstructions> {
  const scheduleHandle = checkInstance(schedule, TimedSchedule, 'schedule').handle;
  const hardwareHandle = checkInstance(hardware, HardwareConfig, 'hardware').handle;
  using compiled = await native.qbloxCompile(scheduleHandle, hardwareHandle);
  return { clusters: readClusters(compiled), generic: readGeneric(compiled) };
}

/**
 * Copies options into the library.
 *
 * @internal
 */
export function writeOptions(handle: QraceControlConversionOptions, options: CompileOptions): void {
  const { inputs = {}, includes = {}, timeStep, loopStrategy, maxOperations } = options;
  for (const [name, value] of Object.entries(checkPlainObject(inputs, 'inputs'))) {
    writeInput(handle, checkText(name, 'the name of an input'), value);
  }
  for (const [name, text] of Object.entries(checkPlainObject(includes, 'includes'))) {
    checkText(name, 'the name of an included file');
    native.conversionOptionsAddInclude(handle, name, checkText(text, `the text of '${name}'`));
  }
  if (timeStep !== undefined) {
    native.conversionOptionsSetTimeStep(handle, checkNumber(timeStep, 'timeStep'));
  }
  if (loopStrategy !== undefined) {
    native.conversionOptionsSetLoopStrategy(handle, findLoopStrategy(loopStrategy));
  }
  if (maxOperations !== undefined) {
    const most = checkCount(maxOperations, 'maxOperations');
    native.conversionOptionsSetMaxOperations(handle, BigInt(most));
  }
}

/**
 * Tells the library which device a program is for, if one is given.
 *
 * @internal
 */
export function writeDevice(handle: QraceControlConversionOptions, device: DeviceConfig | undefined): void {
  if (device !== undefined) {
    const deviceHandle = checkInstance(device, DeviceConfig, 'device').handle;
    native.conversionOptionsSetDevice(handle, deviceHandle);
  }
}

/** Gives an input to the library, as truth values, whole numbers or other numbers. */
function writeInput(handle: QraceControlConversionOptions, name: string, value: unknown): void {
  const dimensions = getDimensions(value);
  const values = [value].flat(Infinity);
  if (values.every((item) => typeof item === 'boolean')) {
    native.conversionOptionsAddBools(handle, name, values, dimensions);
  } else if (values.every(isWhole)) {
    const integers = values.map((item) => checkInteger(item, `the input '${name}'`));
    native.conversionOptionsAddIntegers(handle, name, integers, dimensions);
  } else {
    const numbers = values.map((item) => checkNumber(item, `the input '${name}'`));
    native.conversionOptionsAddFloats(handle, name, numbers, dimensions);
  }
}

/** How long an array is, and each array in it: `[2, 3]` for two lists of three. */
function getDimensions(value: unknown): number[] {
  if (!Array.isArray(value)) {
    return [];
  }
  const inner = value.map(getDimensions);
  const first = inner[0] ?? [];
  if (inner.some((dimensions) => String(dimensions) !== String(first))) {
    throw refuse(`the lists of an input must be as long as one another, not ${describe(value)}`);
  }
  return [value.length, ...first];
}

function isWhole(value: unknown): value is number | bigint {
  return typeof value === 'bigint' || Number.isSafeInteger(value);
}

function readClusters(compiled: QraceControlCompiledInstructions): Map<string, ClusterInstructions> {
  const clusters = new Map<string, ClusterInstructions>();
  const count = native.compiledInstructionsGetNameCount(compiled);
  for (let index = 0; index < count; index++) {
    const name = native.compiledInstructionsGetName(compiled, index)!;
    const handle = native.compiledInstructionsGetCluster(compiled, name);
    clusters.set(name, ClusterInstructions.fromHandle(handle));
  }
  return clusters;
}

function readGeneric(compiled: QraceControlCompiledInstructions): Map<string, number> {
  const settings = new Map<string, number>();
  const count = native.compiledInstructionsGetGenericCount(compiled);
  for (let index = 0; index < count; index++) {
    const { name, value } = native.compiledInstructionsGetGeneric(compiled, index);
    settings.set(name!, value);
  }
  return settings;
}
