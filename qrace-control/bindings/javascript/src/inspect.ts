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

/** What a program declares, read without converting it. */

import { checkOptions, checkText } from './arguments.js';
import { writeOptions } from './compile.js';
import { native } from './native.js';

const OPTION_NAMES = ['includes'];

/** A register a program declares. */
export interface RegisterSummary {
  readonly name: string;
  /** How many it has: 1 if it is declared without a size. */
  readonly size: number;
  /** Whether it is declared outside every block. */
  readonly isGlobal: boolean;
}

/** A `defcal` of a program. */
export interface CalibrationSummary {
  /** The gate, `measure`, `reset` or `delay`. */
  readonly name: string;
  /** What it is defined on, as written: `$0`, or a name that stands for any qubit. */
  readonly qubits: readonly string[];
  readonly argumentCount: number;
  /** Whether it returns something, as a `defcal measure` does. */
  readonly hasResult: boolean;
}

/** An `extern` declaration of a program. */
export interface ExternSummary {
  readonly name: string;
  readonly argumentCount: number;
}

/** What a program declares. */
export interface ProgramSummary {
  /** The qubit registers, `qubit` and `qreg`, in the order they are declared in. */
  readonly qubitRegisters: readonly RegisterSummary[];
  /** The bit registers, `bit` and `creg`, inputs and outputs among them. */
  readonly bitRegisters: readonly RegisterSummary[];
  /** The highest `i` of a hardware qubit `$i` that is named anywhere, if one is. */
  readonly highestHardwareQubit?: number;
  readonly calibrations: readonly CalibrationSummary[];
  readonly externs: readonly ExternSummary[];
  /** The frames that `cal`s and `defcal`s name, in the order they are first named. */
  readonly frames: readonly string[];
}

/** What `inspectProgram` is given besides the program. */
export interface InspectOptions {
  /** The text of each file the program includes, by the name it is included as. */
  includes?: Record<string, string>;
}

/**
 * Reads what a program, and the files it includes, declare, without converting it. Registers of
 * any size are reported, and what a conversion would refuse is not looked for.
 */
export async function inspectProgram(
  program: string,
  options: InspectOptions = {},
): Promise<ProgramSummary> {
  const text = checkText(program, 'program');
  checkOptions(options, 'options', OPTION_NAMES);
  using optionsHandle = native.conversionOptionsNew();
  writeOptions(optionsHandle, options);
  const summary = JSON.parse((await native.qasmInspect(text, optionsHandle))!);
  const highest: number | null = summary.highest_hardware_qubit;
  return {
    qubitRegisters: summary.qubit_registers.map(readRegister),
    bitRegisters: summary.bit_registers.map(readRegister),
    ...(highest !== null && { highestHardwareQubit: highest }),
    calibrations: summary.calibrations.map(readCalibration),
    externs: summary.externs.map(readExtern),
    frames: summary.frames,
  };
}

/** Each reads a value with the names the C ABI gives it in JSON. */
function readRegister(register: any): RegisterSummary {
  return { name: register.name, size: register.size, isGlobal: register.is_global };
}

function readCalibration(calibration: any): CalibrationSummary {
  const { name, qubits, argument_count: argumentCount, has_result: hasResult } = calibration;
  return { name, qubits, argumentCount, hasResult };
}

function readExtern(extern: any): ExternSummary {
  return { name: extern.name, argumentCount: extern.argument_count };
}
