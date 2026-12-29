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

import type { QraceCoupling, QraceTarget, QraceTranspileOptions } from '../generated/qrace/index.js';
import {
  checkBoolean,
  checkCount,
  checkCounts,
  checkInstance,
  checkList,
  checkOpen,
  checkOptions,
  checkText,
  describe,
  refuse,
} from './arguments.js';
import { QuantumCircuit } from './circuit.js';
import { native } from './native.js';

/** The names `TranspileOptions` has. */
const OPTION_NAMES = ['optimizationLevel', 'initialLayout', 'shouldResetQubits'];
/** The levels of optimization there are. */
const LEVELS = [0, 1, 2, 3];

/** A device, as a circuit is fitted to it: its qubits, its gates and which qubits are coupled. */
export class Target {
  readonly #handle: QraceTarget;

  /**
   * A device of `numQubits` qubits, counted from 0. A gate can be on the pairs of qubits in
   * `couplingMap`, either way round, and `basisGates` names its gates as `stdgates.inc` does:
   * `new Target(3, [[0, 1], [1, 2]], ['rx', 'ry', 'rz', 'cz'])`.
   */
  constructor(
    numQubits: number,
    couplingMap: readonly (readonly [qubit1: number, qubit2: number])[],
    basisGates: readonly string[],
  );
  /** @internal */
  constructor(handle: QraceTarget);
  constructor(
    numQubitsOrHandle: number | QraceTarget,
    couplingMap?: readonly (readonly [number, number])[],
    basisGates?: readonly string[],
  ) {
    if (numQubitsOrHandle instanceof native.QraceTarget) {
      this.#handle = numQubitsOrHandle;
      return;
    }
    this.#handle = native.targetNew(
      checkCount(numQubitsOrHandle, 'numQubits'),
      Array.from(checkList(couplingMap, 'couplingMap'), readCoupling),
      Array.from(checkList(basisGates, 'basisGates'), readGate),
    );
  }

  /**
   * The device a device configuration of qrace-control describes, from the text of its JSON or YAML
   * file. Qubits and couplings that are not calibrated are left out.
   */
  static fromDeviceConfig(text: string): Target {
    return new Target(native.targetFromDeviceConfig(checkText(text, 'text')));
  }

  /** @internal */
  get handle(): QraceTarget {
    return checkOpen(this.#handle, 'target');
  }

  /** The numbers of its qubits. One may be missing, as that of a qubit out of use. */
  get qubits(): number[] {
    return native.targetGetQubits(this.handle);
  }

  /** The pairs of qubits a gate can be on, either way round. */
  get couplingMap(): [qubit1: number, qubit2: number][] {
    const couplingMap: [number, number][] = [];
    const count = native.targetGetCouplingCount(this.handle);
    for (let index = 0; index < count; index++) {
      const { qubit1, qubit2 } = native.targetGetCoupling(this.handle, index);
      couplingMap.push([qubit1, qubit2]);
    }
    return couplingMap;
  }

  /** Gives the memory of the target back now. */
  close(): void {
    this.#handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
  }
}

/** How a circuit is fitted to a target. */
export interface TranspileOptions {
  /** How much is done to make the circuit short, from 0 to 3: 2 if left out. */
  optimizationLevel?: number;
  /** The qubit of the target each qubit of the circuit starts on: chosen if left out. */
  initialLayout?: readonly number[];
  /**
   * Whether the circuit starts by resetting the qubits it uses, which a device starts a shot with
   * as the last one left them: true if left out.
   */
  shouldResetQubits?: boolean;
}

/** A circuit fitted to a target, and where its qubits are. */
export interface FittedCircuit {
  /** The circuit on the qubits of the target, which it names as hardware qubits: `$3`. */
  readonly circuit: QuantumCircuit;
  /** The qubit of the target that each qubit of the circuit starts on. */
  readonly initialLayout: number[];
  /** The one it is on at the end, which differs where qubits were swapped to meet. */
  readonly finalLayout: number[];
}

/**
 * Fits a circuit to a device: gives one that does the same with the gates of the target only, on
 * qubits it couples. The circuit is fitted as it is now: what is added to it before the promise is
 * kept changes nothing.
 */
export async function transpile(
  circuit: QuantumCircuit,
  target: Target,
  options: TranspileOptions = {},
): Promise<FittedCircuit> {
  using copy = checkInstance(circuit, QuantumCircuit, 'circuit').copy();
  using device = native.targetCopy(checkInstance(target, Target, 'target').handle);
  using handle = writeOptions(options);
  using fitted = await native.transpile(copy.handle, device, handle);
  return {
    circuit: new QuantumCircuit(native.fittedCircuitGetCircuit(fitted)),
    initialLayout: native.fittedCircuitGetInitialLayout(fitted),
    finalLayout: native.fittedCircuitGetFinalLayout(fitted),
  };
}

/** Copies options into the library, for the caller to close. */
function writeOptions(options: TranspileOptions): QraceTranspileOptions {
  checkOptions(options, 'options', OPTION_NAMES);
  const { optimizationLevel, initialLayout, shouldResetQubits } = options;
  const handle = native.transpileOptionsNew();
  if (optimizationLevel !== undefined) {
    native.transpileOptionsSetOptimizationLevel(handle, checkLevel(optimizationLevel));
  }
  if (initialLayout !== undefined) {
    const layout = checkCounts(initialLayout, 'initialLayout', 'a qubit of initialLayout');
    native.transpileOptionsSetInitialLayout(handle, layout);
  }
  if (shouldResetQubits !== undefined) {
    const shouldReset = checkBoolean(shouldResetQubits, 'shouldResetQubits');
    native.transpileOptionsSetShouldResetQubits(handle, shouldReset);
  }
  return handle;
}

function readGate(gate: unknown): string {
  return checkText(gate, 'a gate of basisGates');
}

function checkLevel(level: number): number {
  if (!LEVELS.includes(level)) {
    throw refuse(`optimizationLevel must be ${LEVELS.join(', ')}, not ${describe(level)}`);
  }
  return level;
}

function readCoupling(pair: unknown): QraceCoupling {
  const qubits = checkCounts(pair, 'a pair of couplingMap', 'a qubit of couplingMap');
  if (qubits.length !== 2) {
    throw refuse(`a pair of couplingMap has 2 qubits, not ${qubits.length}`);
  }
  return { qubit1: qubits[0]!, qubit2: qubits[1]! };
}
