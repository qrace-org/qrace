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

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import {
  AlqError,
  AlqStatus,
  type NoiseModel,
  QuantumCircuit,
  type Register,
  type SimulationOptions,
  SparsePauliOp,
  drawHistogramSvg,
  getExpectationValueOfCounts,
  getStatevector,
  simulate,
} from '@placeholder/alqontrol';

/** A number is rounded to 12 decimals, as its last digits differ between processors. */
const ROUNDING = 1e12;

/** A circuit and what is asked of it: see `crates/interface/c/tests/cases.rs`. */
interface Case {
  name: string;
  circuit?: { qubits: number; clbits: number };
  qasm?: string;
  calls: Call[];
  values?: Record<string, number>;
  is_drawn?: boolean;
  run?: Run;
  has_state?: boolean;
  observable?: [string, number][];
}

/** A method of the circuit, by Qiskit's name, and its arguments. */
interface Call {
  method: string;
  params?: number[];
  qubits?: number[];
  clbits?: number[];
  unit?: 'ns' | 'us' | 'ms' | 's';
  size?: number;
  name?: string;
}

interface Run {
  shots: number;
  seed: number;
  max_qubits?: number;
  noise?: Noise;
}

interface Noise {
  bit_flip?: number;
  phase_flip?: number;
  depolarizing?: number;
  depolarizing_two_qubit?: number;
  readout_0_as_1?: number;
  readout_1_as_0?: number;
  relaxation?: { t1: number; t2: number; gate_seconds: number };
}

type Outcome = Record<string, unknown>;

const cases: Case[] = readJson('cases.json');
const expected: Record<string, Outcome> = readJson('expected.json');

for (const testCase of cases) {
  test(testCase.name, async () => {
    assert.deepEqual(await getOutcomeOrError(testCase), expected[testCase.name]);
  });
}

function readJson(name: string) {
  return JSON.parse(readFileSync(new URL(`../../cases/${name}`, import.meta.url), 'utf8'));
}

async function getOutcomeOrError(testCase: Case): Promise<Outcome> {
  try {
    return await getOutcome(testCase);
  } catch (error) {
    return { error: describeError(error) };
  }
}

/** All that is known of a case, by name. */
async function getOutcome(testCase: Case): Promise<Outcome> {
  const unassigned = getCircuit(testCase);
  const circuit = unassigned.assignParameters(testCase.values ?? {});
  return {
    ...describeCircuit(unassigned),
    ...((testCase.is_drawn ?? true) && (await drawCircuit(circuit))),
    ...(testCase.run && (await runCircuit(circuit, testCase.run, testCase))),
    ...(testCase.has_state && (await describeState(circuit, testCase))),
  };
}

function getCircuit(testCase: Case): QuantumCircuit {
  const { qasm, circuit: size } = testCase;
  const circuit = qasm
    ? QuantumCircuit.fromQasm(qasm)
    : new QuantumCircuit(size?.qubits, size?.clbits);
  for (const call of testCase.calls) {
    makeCall(circuit, call);
  }
  return circuit;
}

function makeCall(circuit: QuantumCircuit, call: Call): void {
  const { method, params = [], qubits = [], clbits = [] } = call;
  switch (method) {
    case 'add_quantum_register':
      return circuit.addQuantumRegister(call.size!, call.name!);
    case 'add_classical_register':
      return circuit.addClassicalRegister(call.size!, call.name!);
    case 'measure':
      return circuit.measure(qubits, clbits);
    case 'measure_all':
      return circuit.measureAll();
    case 'delay':
      return circuit.delay(params[0]!, qubits, call.unit!);
    default:
      return callByName(circuit, method, [...params, ...qubits]);
  }
}

/** Calls a gate, `reset` or `barrier`: a method named as Qiskit's is and given numbers. */
function callByName(circuit: QuantumCircuit, name: string, numbers: number[]): void {
  const method = circuit[name as 'barrier'];
  method.apply(circuit, numbers);
}

function describeCircuit(circuit: QuantumCircuit): Outcome {
  return {
    qasm: circuit.toQasm(),
    num_qubits: circuit.numQubits,
    num_clbits: circuit.numClbits,
    qregs: describeRegisters(circuit.qregs),
    cregs: describeRegisters(circuit.cregs),
    parameters: circuit.parameters,
  };
}

function describeRegisters(registers: Register[]): [string, number][] {
  return registers.map(({ name, size }) => [name, size]);
}

async function drawCircuit(circuit: QuantumCircuit): Promise<Outcome> {
  return {
    text: await circuit.draw(),
    svg: await circuit.draw('svg'),
    depth: circuit.depth(),
    size: circuit.size(),
    count_ops: Object.fromEntries(circuit.countOps()),
  };
}

async function runCircuit(circuit: QuantumCircuit, run: Run, testCase: Case): Promise<Outcome> {
  const result = await simulate(circuit, getSimulationOptions(run));
  const counts = result.getCounts();
  const outcome: Outcome = {
    counts: Object.fromEntries(counts),
    histogram: await drawHistogramSvg(counts),
  };
  if (testCase.observable) {
    const observable = SparsePauliOp.fromList(testCase.observable);
    outcome.expectation_value_of_counts = round(getExpectationValueOfCounts(counts, observable));
  }
  return outcome;
}

function getSimulationOptions(run: Run): SimulationOptions {
  const options: SimulationOptions = { shots: run.shots, seed: run.seed };
  if (run.max_qubits !== undefined) {
    options.maxQubits = run.max_qubits;
  }
  if (run.noise !== undefined) {
    options.noise = getNoise(run.noise);
  }
  return options;
}

function getNoise(noise: Noise): NoiseModel {
  const model: NoiseModel = {
    bitFlip: noise.bit_flip ?? 0,
    phaseFlip: noise.phase_flip ?? 0,
    depolarizing: noise.depolarizing ?? 0,
    depolarizingTwoQubit: noise.depolarizing_two_qubit ?? 0,
    readout0As1: noise.readout_0_as_1 ?? 0,
    readout1As0: noise.readout_1_as_0 ?? 0,
  };
  if (noise.relaxation !== undefined) {
    const { t1, t2, gate_seconds: gateSeconds } = noise.relaxation;
    model.relaxation = { t1, t2, gateSeconds };
  }
  return model;
}

async function describeState(circuit: QuantumCircuit, testCase: Case): Promise<Outcome> {
  const state = await getStatevector(circuit);
  const outcome: Outcome = {
    amplitudes: state.amplitudes().map(({ re, im }) => [round(re), round(im)]),
    probabilities: state.probabilities().map(round),
  };
  if (testCase.observable) {
    const observable = SparsePauliOp.fromList(testCase.observable);
    outcome.expectation_value_of_state = round(state.expectationValue(observable));
  }
  return outcome;
}

function round(number: number): number {
  // Adding 0 makes 0 of the -0 a small negative number is rounded to.
  return Math.round(number * ROUNDING) / ROUNDING + 0;
}

function describeError(error: unknown): Outcome {
  if (!(error instanceof AlqError)) {
    throw error;
  }
  const kinds = Object.entries(AlqStatus);
  const kind = kinds.find(([, value]) => value === error.kind)?.[0];
  return { kind, line: error.line, column: error.column, message: error.message };
}
