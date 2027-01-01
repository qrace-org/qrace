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

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import {
  QraceError,
  type Counts,
  type NoiseModel,
  QuantumCircuit,
  type Register,
  type SimulationOptions,
  SparsePauliOp,
  Target,
  type TranspileOptions,
  adder,
  convertQasm2,
  drawHistogramSvg,
  efficientSu2,
  formatQasm,
  getCountsOfShots,
  getExpectationValue,
  getExpectationValueOfCounts,
  getGradient,
  getStatevector,
  groverOperator,
  groverOracle,
  multiplier,
  optimalNumIterations,
  phaseEstimation,
  prepareState,
  qaoaAnsatz,
  qft,
  realAmplitudes,
  simulate,
  transpile,
} from 'qrace';

import {
  type Algorithm,
  type Call,
  type Case,
  type Combination,
  type Drawing,
  type Fit,
  getCasesPath,
  type Noise,
  readCasesFile,
  type Run,
} from './utils/cases.mts';

/**
 * How far apart two numbers may be that are the same, as their last digits differ between
 * processors.
 */
const TOLERANCE = 1e-9;

type Outcome = Record<string, unknown>;

const cases: Case[] = readCasesFile('cases.json');
const expected: Record<string, Outcome> = readCasesFile('expected.json');

for (const testCase of cases) {
  test(testCase.name, async () => {
    assertSame(await getOutcomeOrError(testCase), expected[testCase.name], testCase.name);
  });
}

/** Checks that two values are the same, but for the last digits of their numbers. */
function assertSame(actual: unknown, wanted: unknown, place: string): void {
  if (typeof actual === 'number' && typeof wanted === 'number') {
    const isNear = Math.abs(actual - wanted) <= TOLERANCE;
    assert.ok(isNear, `${place} is ${actual}, and not ${wanted}`);
  } else if (isObject(actual) && isObject(wanted)) {
    assert.deepEqual(Object.keys(actual).sort(), Object.keys(wanted).sort(), place);
    for (const [name, value] of Object.entries(actual)) {
      assertSame(value, wanted[name], `${place}, ${name}`);
    }
  } else {
    assert.equal(actual, wanted, place);
  }
}

/** Whether a value is an array or an object, whose values are compared each by its name. */
function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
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
  if (testCase.counts) {
    return describeCounts(new Map(testCase.counts), testCase);
  }
  const unassigned = getCircuit(testCase);
  const circuit = unassigned.assignParameters(testCase.values ?? {});
  return {
    ...writePrograms(testCase),
    ...(testCase.search && describeSearch(testCase.search)),
    ...(testCase.calls_on_copy && changeCopy(unassigned, testCase.calls_on_copy)),
    ...(testCase.combinations && combineCircuit(unassigned, testCase.combinations)),
    ...describeCircuit(unassigned),
    ...(testCase.has_gradient && (await describeGradient(unassigned, testCase))),
    ...drawCircuit(circuit, testCase),
    ...measureSize(circuit),
    ...(testCase.run && (await runCircuit(circuit, testCase.run, testCase))),
    ...(testCase.has_state && (await describeState(circuit, testCase))),
    ...(testCase.has_expectation_value && {
      expectation_value: await getExpectationValue(
        circuit,
        SparsePauliOp.fromList(testCase.observable!),
      ),
    }),
    ...(testCase.measured && {
      counts_of_shots: [...getCountsOfShots(circuit, testCase.measured)],
    }),
    ...(testCase.fit && { fitted: await fitCircuit(circuit, testCase.fit, testCase) }),
  };
}

/** The program of the case, formatted and as OpenQASM 3, if it is asked for so. */
function writePrograms(testCase: Case): Outcome {
  const { qasm = '' } = testCase;
  return {
    ...(testCase.is_formatted && { formatted: formatQasm(qasm) }),
    ...(testCase.is_converted && { converted: convertQasm2(qasm) }),
  };
}

function describeSearch(search: NonNullable<Case['search']>): Outcome {
  const steps = optimalNumIterations(search.num_solutions, search.num_qubits);
  return { optimal_num_iterations: steps };
}

function getCircuit(testCase: Case): QuantumCircuit {
  const circuit = startCircuit(testCase);
  for (const call of testCase.calls ?? []) {
    makeCall(circuit, call);
  }
  return circuit;
}

function startCircuit({ qasm, qasm_file: file, algorithm, circuit: size }: Case): QuantumCircuit {
  if (qasm !== undefined) {
    return QuantumCircuit.fromQasm(qasm);
  }
  if (file !== undefined) {
    return QuantumCircuit.fromQasmFile(getCasesPath(file));
  }
  if (algorithm !== undefined) {
    return makeAlgorithm(algorithm);
  }
  return new QuantumCircuit(size?.qubits, size?.clbits);
}

function makeAlgorithm(algorithm: Algorithm): QuantumCircuit {
  const { num_qubits: numQubits = 0, entanglement, reps } = algorithm;
  switch (algorithm.name) {
    case 'qft':
      return qft(numQubits);
    case 'phase_estimation':
      return phaseEstimation(numQubits, QuantumCircuit.fromQasm(algorithm.unitary!));
    case 'grover_oracle':
      return groverOracle(algorithm.marked_states!);
    case 'grover_operator': {
      const start = algorithm.state_preparation;
      return groverOperator(
        QuantumCircuit.fromQasm(algorithm.oracle!),
        start === undefined ? start : QuantumCircuit.fromQasm(start),
      );
    }
    case 'real_amplitudes':
      return realAmplitudes(numQubits, entanglement, reps);
    case 'efficient_su2':
      return efficientSu2(numQubits, entanglement, reps);
    case 'qaoa_ansatz':
      return qaoaAnsatz(SparsePauliOp.fromList(algorithm.cost_operator!), reps);
    case 'adder':
      return adder(numQubits);
    case 'multiplier':
      return multiplier(numQubits);
    case 'prepare_state':
      return prepareState(algorithm.amplitudes!.map(([re, im]) => ({ re, im })));
    default:
      throw new Error(`there is no ready-made circuit '${algorithm.name}'`);
  }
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
    case 'append':
      return circuit.append(call.name!, params, qubits);
    default:
      return callByName(circuit, method, [...params, ...qubits]);
  }
}

/** Calls a gate, `reset` or `barrier`: a method named as Qiskit's is and given numbers. */
function callByName(circuit: QuantumCircuit, name: string, numbers: number[]): void {
  const method = circuit[name as 'barrier'];
  method.apply(circuit, numbers);
}

function changeCopy(circuit: QuantumCircuit, calls: Call[]): Outcome {
  const copy = circuit.copy();
  for (const call of calls) {
    makeCall(copy, call);
  }
  return { qasm_of_copy: copy.toQasm() };
}

function combineCircuit(circuit: QuantumCircuit, combinations: Combination[]): Outcome {
  const programs = combinations.map((combination) => combine(circuit, combination).toQasm());
  return { combinations: programs };
}

function combine(circuit: QuantumCircuit, combination: Combination): QuantumCircuit {
  switch (combination.method) {
    case 'compose': {
      const other = QuantumCircuit.fromQasm(combination.qasm!);
      return circuit.compose(other, combination.qubits, combination.clbits);
    }
    case 'inverse':
      return circuit.inverse();
    case 'control':
      return circuit.control(combination.num_ctrl_qubits);
    case 'power':
      return circuit.power(combination.exponent!);
  }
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

async function describeGradient(circuit: QuantumCircuit, testCase: Case): Promise<Outcome> {
  const observable = SparsePauliOp.fromList(testCase.observable!);
  const gradient = await getGradient(circuit, testCase.values!, observable);
  return { gradient: [...gradient] };
}

function drawCircuit(circuit: QuantumCircuit, { drawings = [] }: Case): Outcome {
  return {
    text: circuit.draw(),
    svg: circuit.draw('svg'),
    latex: circuit.draw('latex'),
    drawings: drawings.map((drawing) => drawWithOptions(circuit, drawing)),
  };
}

function measureSize(circuit: QuantumCircuit): Outcome {
  return {
    depth: circuit.depth(),
    size: circuit.size(),
    count_ops: [...circuit.countOps()],
  };
}

function drawWithOptions(circuit: QuantumCircuit, { output, ...options }: Drawing): string {
  return circuit.draw(output, options);
}

async function runCircuit(circuit: QuantumCircuit, run: Run, testCase: Case): Promise<Outcome> {
  const result = await simulate(circuit, getSimulationOptions(run));
  return {
    shots: result.shots,
    seed: Number(result.seed),
    ...describeCounts(result.getCounts(), testCase),
  };
}

function describeCounts(counts: Counts, testCase: Case): Outcome {
  const { should_show_probabilities: shouldShowProbabilities = false, ...options } =
    testCase.histogram ?? {};
  const outcome: Outcome = {
    counts: [...counts],
    histogram: drawHistogramSvg(counts, { ...options, shouldShowProbabilities }),
  };
  if (testCase.observable) {
    const observable = SparsePauliOp.fromList(testCase.observable);
    Object.assign(outcome, describeObservable(observable));
    outcome.expectation_value_of_counts = getExpectationValueOfCounts(counts, observable);
  }
  return outcome;
}

function describeObservable(observable: SparsePauliOp): Outcome {
  return {
    observable: observable.toList(),
    num_qubits_of_observable: observable.numQubits,
  };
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
    amplitudes: state.amplitudes().map(({ re, im }) => [re, im]),
    probabilities: [...state.probabilities()],
    probabilities_dict: [...state.probabilitiesDict()],
  };
  if (testCase.observable) {
    const observable = SparsePauliOp.fromList(testCase.observable);
    Object.assign(outcome, describeObservable(observable));
    outcome.expectation_value_of_state = state.expectationValue(observable);
  }
  return outcome;
}

/**
 * What a circuit is once it is fitted. Its program is not in it: the last digits of its angles
 * differ between processors.
 */
async function fitCircuit(circuit: QuantumCircuit, fit: Fit, testCase: Case): Promise<Outcome> {
  const target = getTarget(fit);
  const fitted = await transpile(circuit, target, getTranspileOptions(fit));
  return {
    qubits: target.qubits,
    coupling_map: target.couplingMap,
    initial_layout: fitted.initialLayout,
    final_layout: fitted.finalLayout,
    ...measureSize(fitted.circuit),
    ...(testCase.run && (await runCircuit(fitted.circuit, testCase.run, testCase))),
  };
}

function getTarget(fit: Fit): Target {
  if (fit.device_config !== undefined) {
    return Target.fromDeviceConfig(readFileSync(getCasesPath(fit.device_config), 'utf8'));
  }
  return new Target(fit.num_qubits!, fit.coupling_map!, fit.basis_gates!);
}

function getTranspileOptions(fit: Fit): TranspileOptions {
  const options: TranspileOptions = {};
  if (fit.optimization_level !== undefined) {
    options.optimizationLevel = fit.optimization_level;
  }
  if (fit.initial_layout !== undefined) {
    options.initialLayout = fit.initial_layout;
  }
  if (fit.should_reset_qubits !== undefined) {
    options.shouldResetQubits = fit.should_reset_qubits;
  }
  return options;
}

function describeError(error: unknown): Outcome {
  if (!(error instanceof QraceError)) {
    throw error;
  }
  const { kind, line, column, message } = error;
  return { kind, line, column, message };
}
