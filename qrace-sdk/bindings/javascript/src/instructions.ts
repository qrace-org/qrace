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

import type { QraceInstructions } from '../generated/qrace/index.js';
import { native } from './native.js';

/** One thing a circuit does. */
export interface Instruction {
  /**
   * The name of a gate, or `gphase`, `measure`, `reset`, `barrier`, `delay`, `set_bit` or
   * `if_else`.
   */
  name: string;
  /** The angles in radians, the seconds of a delay, or the 0 or 1 that a bit is set to. */
  params: number[];
  /** The qubits it is on: the controls of a gate and then its targets. */
  qubits: number[];
  /** The bits it writes, after those that an `if_else` reads. */
  clbits: number[];
  /** What an `if_else` is decided by, and null for any other instruction. */
  condition: Condition | null;
  /** What an `if_else` does if its condition holds. */
  ifBlock: Instruction[];
  /** What it does if not. */
  elseBlock: Instruction[];
}

/** What an `if_else` asks of bits: whether the number they make is one of some. */
export interface Condition {
  /** The first is the lowest bit of the number. */
  clbits: number[];
  values: number[];
}

/**
 * Copies instructions out of the library.
 *
 * @internal
 */
export function readInstructions(instructions: QraceInstructions): Instruction[] {
  const read: Instruction[] = [];
  const count = native.instructionsGetCount(instructions);
  for (let index = 0; index < count; index++) {
    using ifBlock = native.instructionsGetIfBlock(instructions, index);
    using elseBlock = native.instructionsGetElseBlock(instructions, index);
    read.push({
      name: native.instructionsGetName(instructions, index)!,
      params: [...native.instructionsGetParams(instructions, index)],
      qubits: native.instructionsGetQubits(instructions, index),
      clbits: native.instructionsGetClbits(instructions, index),
      condition: readCondition(instructions, index),
      ifBlock: readInstructions(ifBlock),
      elseBlock: readInstructions(elseBlock),
    });
  }
  return read;
}

function readCondition(instructions: QraceInstructions, index: number): Condition | null {
  const clbits = native.instructionsGetConditionClbits(instructions, index);
  if (clbits.length === 0) {
    return null;
  }
  const values = native.instructionsGetConditionValues(instructions, index);
  return { clbits, values: values.map(Number) };
}
