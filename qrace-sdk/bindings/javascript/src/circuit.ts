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

import type { AlqQuantumCircuit } from '../generated/alqontrol/index.js';
import { readCounts } from './counts.js';
import { type DrawOptions, drawSvg, drawText, type SvgOptions } from './drawing.js';
import { native } from './native.js';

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
  /** @internal */
  handle: AlqQuantumCircuit;

  /** A circuit of qubits in a register `q` and bits in a register `c`. */
  constructor(numQubits = 0, numClbits = 0) {
    this.handle = native.quantumCircuitNew(numQubits, numClbits);
  }

  /** The circuit an OpenQASM 3 program is, or an OpenQASM 2 one. All of it is kept. */
  static fromQasm(qasm: string): QuantumCircuit {
    return QuantumCircuit.#fromHandle(native.quantumCircuitFromQasm(qasm));
  }

  /** The circuit of a program in a file, with the files it includes, read from beside it. */
  static fromQasmFile(path: string): QuantumCircuit {
    return QuantumCircuit.#fromHandle(native.quantumCircuitFromQasmFile(path));
  }

  static #fromHandle(handle: AlqQuantumCircuit): QuantumCircuit {
    const circuit = new QuantumCircuit();
    circuit.handle.close();
    circuit.handle = handle;
    return circuit;
  }

  /** A circuit of its own that is the same: a change to one is no change to the other. */
  copy(): QuantumCircuit {
    return QuantumCircuit.#fromHandle(native.quantumCircuitCopy(this.handle));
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
    native.quantumCircuitAddQuantumRegister(this.handle, size, name);
  }

  /** Adds bits under a name, numbered after the ones there are. */
  addClassicalRegister(size: number, name: string): void {
    native.quantumCircuitAddClassicalRegister(this.handle, size, name);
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
  p(theta: number, qubit: number): void {
    this.append('p', [theta], [qubit]);
  }

  /** A rotation by `theta` about the x axis. */
  rx(theta: number, qubit: number): void {
    this.append('rx', [theta], [qubit]);
  }

  /** A rotation by `theta` about the y axis. */
  ry(theta: number, qubit: number): void {
    this.append('ry', [theta], [qubit]);
  }

  /** A rotation by `phi` about the z axis. */
  rz(phi: number, qubit: number): void {
    this.append('rz', [phi], [qubit]);
  }

  /** Any gate on one qubit, by its three angles: OpenQASM's `U`. */
  u(theta: number, phi: number, lam: number, qubit: number): void {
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
  cp(theta: number, control: number, target: number): void {
    this.append('cp', [theta], [control, target]);
  }

  /** `rx` on the target if the control is 1. */
  crx(theta: number, control: number, target: number): void {
    this.append('crx', [theta], [control, target]);
  }

  /** `ry` on the target if the control is 1. */
  cry(theta: number, control: number, target: number): void {
    this.append('cry', [theta], [control, target]);
  }

  /** `rz` on the target if the control is 1. */
  crz(theta: number, control: number, target: number): void {
    this.append('crz', [theta], [control, target]);
  }

  /** Qiskit's `u` on the target, with a phase of `gamma` more, if the control is 1. */
  cu(
    theta: number,
    phi: number,
    lam: number,
    gamma: number,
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
  append(name: string, params: number[], qubits: number[]): void {
    native.quantumCircuitAppend(this.handle, name, params, qubits);
  }

  /**
   * Measures a qubit into a bit, or each qubit of a list into the bit at its place in the
   * other: `measure([0, 1], [0, 1])`. If one of a list cannot be measured, those before it are.
   */
  measure(qubits: number | number[], clbits: number | number[]): void {
    const qubitList = toList(qubits);
    const clbitList = toList(clbits);
    if (qubitList.length !== clbitList.length) {
      throw new RangeError(
        `${qubitList.length} qubits cannot be measured into ${clbitList.length} bits`,
      );
    }
    for (const [place, qubit] of qubitList.entries()) {
      native.quantumCircuitMeasure(this.handle, qubit, clbitList[place]!);
    }
  }

  /** Measures every qubit into a new register of bits, `meas`, after a barrier. */
  measureAll(): void {
    native.quantumCircuitMeasureAll(this.handle);
  }

  /** Puts a qubit back to 0. */
  reset(qubit: number): void {
    native.quantumCircuitReset(this.handle, qubit);
  }

  /** A barrier on these qubits, or on all of them if none is given. */
  barrier(...qubits: number[]): void {
    native.quantumCircuitBarrier(this.handle, qubits);
  }

  /** Makes a qubit wait, or each qubit of a list, or all of them for an empty list. */
  delay(duration: number, qubits: number | number[], unit: 'ns' | 'us' | 'ms' | 's'): void {
    native.quantumCircuitDelay(this.handle, duration, toList(qubits), unit);
  }

  /**
   * A new circuit with these parameters given values: `assignParameters({ theta: 0.5 })`. The
   * others stay parameters, and this circuit is not changed.
   */
  assignParameters(values: Record<string, number>): QuantumCircuit {
    const names = Object.keys(values);
    const numbers = Object.values(values);
    const assigned = native.quantumCircuitAssignParameters(this.handle, names, numbers);
    return QuantumCircuit.#fromHandle(assigned);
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

  /** The circuit as the text of an OpenQASM 3 program. */
  toQasm(): string {
    return native.quantumCircuitToQasm(this.handle)!;
  }

  /** The circuit drawn as text for a terminal, or as the text of an SVG file for a page. */
  draw(output?: 'text', options?: DrawOptions): Promise<string>;
  draw(output: 'svg', options?: SvgOptions): Promise<string>;
  async draw(output: 'text' | 'svg' = 'text', options: DrawOptions | SvgOptions = {}) {
    using circuit = this.copy();
    switch (output) {
      case 'text':
        return await drawText(circuit.handle, options);
      case 'svg':
        return await drawSvg(circuit.handle, options);
      default:
        throw new TypeError(`a circuit is drawn as 'text' or 'svg', not as '${output}'`);
    }
  }

  /** Gives the memory of the circuit back now. */
  close(): void {
    this.handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
  }
}

function toList(numbers: number | number[]): number[] {
  return Array.isArray(numbers) ? numbers : [numbers];
}
