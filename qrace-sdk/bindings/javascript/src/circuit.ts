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

import type { QraceQuantumCircuit } from '../generated/qrace/index.js';
import {
  checkCount,
  checkCounts,
  checkExponent,
  checkInstance,
  checkList,
  checkNamedNumbers,
  checkNumber,
  checkNumbers,
  checkOpen,
  checkText,
  refuse,
  writeAngle,
} from './arguments.js';
import { readCounts } from './counts.js';
import {
  type DrawOptions,
  drawLatex,
  drawSvg,
  drawText,
  type LatexOptions,
  type SvgOptions,
} from './drawing.js';
import { type Instruction, readInstructions } from './instructions.js';
import { native } from './native.js';

/** The name that the notebooks of Deno look for on what a cell gives. */
const NOTEBOOK_DISPLAY: unique symbol = Symbol.for('Jupyter.display');

/** An angle in radians, or the text of an expression with parameters in it: `2 * theta`. */
export type Angle = number | string;

/** Some qubits, or some bits, under one name. */
export interface Register {
  name: string;
  size: number;
}

/**
 * A quantum circuit, built with Qiskit's methods. It is an OpenQASM 3 program underneath.
 *
 * A qubit is a number, from 0 in the order the qubits were added, and so is a bit. Angles are
 * in radians. The memory of a circuit is given back when it is closed, or some time after
 * nothing uses it any more.
 */
export class QuantumCircuit {
  readonly #handle: QraceQuantumCircuit;

  /** A circuit of qubits in a register `q` and bits in a register `c`. */
  constructor(numQubits?: number, numClbits?: number);
  /** @internal */
  constructor(handle: QraceQuantumCircuit);
  constructor(numQubitsOrHandle: number | QraceQuantumCircuit = 0, numClbits = 0) {
    if (numQubitsOrHandle instanceof native.QraceQuantumCircuit) {
      this.#handle = numQubitsOrHandle;
      return;
    }
    this.#handle = native.quantumCircuitNew(
      checkCount(numQubitsOrHandle, 'numQubits'),
      checkCount(numClbits, 'numClbits'),
    );
  }

  /** The circuit an OpenQASM 3 program is, or an OpenQASM 2 one. All of it is kept. */
  static fromQasm(qasm: string): QuantumCircuit {
    return new QuantumCircuit(native.quantumCircuitFromQasm(checkText(qasm, 'qasm')));
  }

  /** The circuit of a program in a file, with the files it includes, read from beside it. */
  static fromQasmFile(path: string): QuantumCircuit {
    const handle = native.quantumCircuitFromQasmFile(checkText(path, 'path'));
    return new QuantumCircuit(handle);
  }

  /** @internal */
  get handle(): QraceQuantumCircuit {
    return checkOpen(this.#handle, 'circuit');
  }

  /** A circuit of its own that is the same: a change to one is no change to the other. */
  copy(): QuantumCircuit {
    return new QuantumCircuit(native.quantumCircuitCopy(this.handle));
  }

  /** How many qubits the circuit has. */
  get numQubits(): number {
    return native.quantumCircuitNumQubits(this.handle);
  }

  /** How many bits the circuit has. */
  get numClbits(): number {
    return native.quantumCircuitNumClbits(this.handle);
  }

  /** The registers of qubits, in the order of their qubits. */
  get qregs(): Register[] {
    const qregs: Register[] = [];
    const count = native.quantumCircuitGetQregCount(this.handle);
    for (let index = 0; index < count; index++) {
      const { name, size } = native.quantumCircuitGetQreg(this.handle, index);
      qregs.push({ name: name!, size });
    }
    return qregs;
  }

  /** The registers of bits, in the order of their bits. */
  get cregs(): Register[] {
    const cregs: Register[] = [];
    const count = native.quantumCircuitGetCregCount(this.handle);
    for (let index = 0; index < count; index++) {
      const { name, size } = native.quantumCircuitGetCreg(this.handle, index);
      cregs.push({ name: name!, size });
    }
    return cregs;
  }

  /** The names of the parameters that have no value yet: the inputs of the program. */
  get parameters(): string[] {
    const names: string[] = [];
    const count = native.quantumCircuitGetParameterCount(this.handle);
    for (let index = 0; index < count; index++) {
      names.push(native.quantumCircuitGetParameter(this.handle, index)!);
    }
    return names;
  }

  /** Adds qubits under a name, numbered after the ones there are. */
  addQuantumRegister(size: number, name: string): void {
    const count = checkCount(size, 'size');
    native.quantumCircuitAddQuantumRegister(this.handle, count, checkText(name, 'name'));
  }

  /** Adds bits under a name, numbered after the ones there are. */
  addClassicalRegister(size: number, name: string): void {
    const count = checkCount(size, 'size');
    native.quantumCircuitAddClassicalRegister(this.handle, count, checkText(name, 'name'));
  }

  /** The Hadamard gate. */
  h(qubit: number): void {
    this.append('h', [], [qubit]);
  }

  /** The Pauli X gate: a bit flip. */
  x(qubit: number): void {
    this.append('x', [], [qubit]);
  }

  /** The Pauli Y gate. */
  y(qubit: number): void {
    this.append('y', [], [qubit]);
  }

  /** The Pauli Z gate: a phase flip. */
  z(qubit: number): void {
    this.append('z', [], [qubit]);
  }

  /** The square root of Z. */
  s(qubit: number): void {
    this.append('s', [], [qubit]);
  }

  /** The inverse of `s`. */
  sdg(qubit: number): void {
    this.append('sdg', [], [qubit]);
  }

  /** The square root of `s`. */
  t(qubit: number): void {
    this.append('t', [], [qubit]);
  }

  /** The inverse of `t`. */
  tdg(qubit: number): void {
    this.append('tdg', [], [qubit]);
  }

  /** The square root of X. */
  sx(qubit: number): void {
    this.append('sx', [], [qubit]);
  }

  /** The gate that does nothing. */
  id(qubit: number): void {
    this.append('id', [], [qubit]);
  }

  /** A phase of `theta` on 1, and none on 0. */
  p(theta: Angle, qubit: number): void {
    this.append('p', [theta], [qubit]);
  }

  /** A rotation by `theta` about the x axis. */
  rx(theta: Angle, qubit: number): void {
    this.append('rx', [theta], [qubit]);
  }

  /** A rotation by `theta` about the y axis. */
  ry(theta: Angle, qubit: number): void {
    this.append('ry', [theta], [qubit]);
  }

  /** A rotation by `phi` about the z axis. */
  rz(phi: Angle, qubit: number): void {
    this.append('rz', [phi], [qubit]);
  }

  /** Any gate on one qubit, by its three angles: OpenQASM's `U`. */
  u(theta: Angle, phi: Angle, lam: Angle, qubit: number): void {
    this.append('U', [theta, phi, lam], [qubit]);
  }

  /** X on the target if the control is 1: the CNOT gate. */
  cx(control: number, target: number): void {
    this.append('cx', [], [control, target]);
  }

  /** Y on the target if the control is 1. */
  cy(control: number, target: number): void {
    this.append('cy', [], [control, target]);
  }

  /** Z on the target if the control is 1. */
  cz(control: number, target: number): void {
    this.append('cz', [], [control, target]);
  }

  /** A Hadamard gate on the target if the control is 1. */
  ch(control: number, target: number): void {
    this.append('ch', [], [control, target]);
  }

  /** `p` on the target if the control is 1. */
  cp(theta: Angle, control: number, target: number): void {
    this.append('cp', [theta], [control, target]);
  }

  /** `rx` on the target if the control is 1. */
  crx(theta: Angle, control: number, target: number): void {
    this.append('crx', [theta], [control, target]);
  }

  /** `ry` on the target if the control is 1. */
  cry(theta: Angle, control: number, target: number): void {
    this.append('cry', [theta], [control, target]);
  }

  /** `rz` on the target if the control is 1. */
  crz(theta: Angle, control: number, target: number): void {
    this.append('crz', [theta], [control, target]);
  }

  /** Qiskit's `u` on the target, with a phase of `gamma` more, if the control is 1. */
  cu(
    theta: Angle,
    phi: Angle,
    lam: Angle,
    gamma: Angle,
    control: number,
    target: number,
  ): void {
    this.append('cu', [theta, phi, lam, gamma], [control, target]);
  }

  /** Two qubits change places. */
  swap(qubit1: number, qubit2: number): void {
    this.append('swap', [], [qubit1, qubit2]);
  }

  /** X on the target if both controls are 1: the Toffoli gate. */
  ccx(control1: number, control2: number, target: number): void {
    this.append('ccx', [], [control1, control2, target]);
  }

  /** The two targets change places if the control is 1: the Fredkin gate. */
  cswap(control: number, target1: number, target2: number): void {
    this.append('cswap', [], [control, target1, target2]);
  }

  /**
   * Applies a gate by its name: any above, another of `stdgates.inc`, or one the program
   * defines.
   */
  append(name: string, params: readonly Angle[], qubits: readonly number[]): void {
    const gate = checkText(name, 'name');
    const angles = Array.from(checkList(params, 'params'));
    const places = checkCounts(qubits, 'qubits', `a qubit of '${gate}'`);
    const angleName = `an angle of '${gate}'`;
    if (angles.some((angle) => typeof angle === 'string')) {
      const texts = angles.map((angle) => writeAngle(angle, angleName));
      native.quantumCircuitAppendExpressions(this.handle, gate, texts, places);
    } else {
      native.quantumCircuitAppend(this.handle, gate, checkNumbers(angles, 'params', angleName), places);
    }
  }

  /**
   * Measures a qubit into a bit, or each qubit of a list into the bit at its place in the
   * other: `measure([0, 1], [0, 1])`. If one of a list cannot be measured, those before it are.
   */
  measure(qubits: number | readonly number[], clbits: number | readonly number[]): void {
    const circuit = this.handle;
    const qubitList = checkCounts(toList(qubits), 'qubits', 'a qubit to measure');
    const clbitList = checkCounts(toList(clbits), 'clbits', 'a bit to measure into');
    if (qubitList.length !== clbitList.length) {
      const counts = `${qubitList.length} qubits cannot be measured into ${clbitList.length} bits`;
      throw refuse(counts);
    }
    for (const [place, qubit] of qubitList.entries()) {
      native.quantumCircuitMeasure(circuit, qubit, clbitList[place]!);
    }
  }

  /** Measures every qubit into a new register of bits, `meas`, after a barrier. */
  measureAll(): void {
    native.quantumCircuitMeasureAll(this.handle);
  }

  /** Puts a qubit back to 0. */
  reset(qubit: number): void {
    native.quantumCircuitReset(this.handle, checkCount(qubit, 'qubit'));
  }

  /** A barrier on these qubits, or on all of them if none is given. */
  barrier(...qubits: number[]): void {
    const places = checkCounts(qubits, 'qubits', 'a qubit of a barrier');
    native.quantumCircuitBarrier(this.handle, places);
  }

  /** Makes a qubit wait, or each qubit of a list, or all of them for an empty list. */
  delay(
    duration: number,
    qubits: number | readonly number[],
    unit: 'ns' | 'us' | 'ms' | 's',
  ): void {
    const time = checkNumber(duration, 'duration');
    const places = checkCounts(toList(qubits), 'qubits', 'a qubit of a delay');
    native.quantumCircuitDelay(this.handle, time, places, checkText(unit, 'unit'));
  }

  /**
   * A new circuit with these parameters given values: `assignParameters({ theta: 0.5 })`. The
   * others stay parameters, and this circuit is not changed.
   */
  assignParameters(values: Record<string, number>): QuantumCircuit {
    const { names, numbers } = checkNamedNumbers(values, 'values');
    const assigned = native.quantumCircuitAssignParameters(this.handle, names, numbers);
    return new QuantumCircuit(assigned);
  }

  /**
   * A new circuit: this one with another after it. Qubit `n` of the other is the `n`th of
   * `qubits`, and its bit `n` the `n`th of `clbits`: `compose(other, [2, 0])`. With none given,
   * they are the first of this circuit's.
   */
  compose(
    other: QuantumCircuit,
    qubits: number | readonly number[] = [],
    clbits: number | readonly number[] = [],
  ): QuantumCircuit {
    const added = checkInstance(other, QuantumCircuit, 'other').handle;
    const places = checkCounts(toList(qubits), 'qubits', 'a qubit to compose on');
    const bits = checkCounts(toList(clbits), 'clbits', 'a bit to compose on');
    const composed = native.quantumCircuitCompose(this.handle, added, places, bits);
    return new QuantumCircuit(composed);
  }

  /** A new circuit that undoes this one: the inverse of each gate, the last first. */
  inverse(): QuantumCircuit {
    return new QuantumCircuit(native.quantumCircuitInverse(this.handle));
  }

  /**
   * A new circuit that does what this one does where `numCtrlQubits` more qubits are all 1. They
   * are its first qubits, in a register `control`.
   */
  control(numCtrlQubits = 1): QuantumCircuit {
    const count = checkCount(numCtrlQubits, 'numCtrlQubits');
    return new QuantumCircuit(native.quantumCircuitControl(this.handle, count));
  }

  /** A new circuit that does this one `exponent` times, or its inverse if that is below 0. */
  power(exponent: number): QuantumCircuit {
    const times = checkExponent(exponent, 'exponent');
    return new QuantumCircuit(native.quantumCircuitPower(this.handle, times));
  }

  /** How many steps the circuit takes if operations on different qubits are done at once. */
  depth(): number {
    return native.quantumCircuitDepth(this.handle);
  }

  /** How many gates, measurements, resets and delays the circuit has. */
  size(): number {
    return native.quantumCircuitSize(this.handle);
  }

  /** How many of each operation the circuit has, by name. */
  countOps(): Map<string, number> {
    using counts = native.quantumCircuitCountOps(this.handle);
    return readCounts(counts);
  }

  /** What the circuit does: its loops are run, and its definitions opened down to the gates. */
  instructions(): Instruction[] {
    using instructions = native.quantumCircuitGetInstructions(this.handle);
    return readInstructions(instructions);
  }

  /** The circuit as the text of an OpenQASM 3 program. */
  toQasm(): string {
    return native.quantumCircuitToQasm(this.handle)!;
  }

  /**
   * The circuit drawn as text for a terminal, as the text of an SVG file for a page, or as that of
   * a LaTeX file for a paper, which uses the package quantikz.
   */
  draw(output?: 'text', options?: DrawOptions): string;
  draw(output: 'svg', options?: SvgOptions): string;
  draw(output: 'latex', options?: LatexOptions): string;
  draw(output: 'text' | 'svg' | 'latex', options?: DrawOptions): string;
  draw(
    output: 'text' | 'svg' | 'latex' = 'text',
    options: DrawOptions | SvgOptions | LatexOptions = {},
  ): string {
    switch (output) {
      case 'text':
        return drawText(this.handle, options);
      case 'svg':
        return drawSvg(this.handle, options);
      case 'latex':
        return drawLatex(this.handle, options);
      default:
        throw refuse(`a circuit is drawn as 'text', 'svg' or 'latex', not as '${output}'`);
    }
  }

  /** Draws the circuit for a notebook, which calls this to show it. */
  [NOTEBOOK_DISPLAY](): Record<string, string> {
    return { 'image/svg+xml': this.draw('svg'), 'text/plain': this.draw() };
  }

  /** Gives the memory of the circuit back now. */
  close(): void {
    this.#handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
  }
}

/** What a method takes for one number or for a list of them, as a list. */
function toList(numbers: unknown): unknown {
  return Array.isArray(numbers) ? numbers : [numbers];
}
