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
//
// Generated from the abi.json of alqontrol by rfqontrol-bindgen. Do not edit.

'use strict';

const { join } = require('node:path');

/** The version of the library this was generated from. */
const version = '2026.12.0';

/**
 * The addon: the file the environment variable ALQONTROL_ADDON names, or else
 * alqontrol.node beside this file.
 */
function loadAddon() {
  const path = process.env.ALQONTROL_ADDON ?? join(__dirname, 'alqontrol.node');
  const loaded = { exports: {} };
  process.dlopen(loaded, path);
  return loaded.exports;
}

const addon = loadAddon();

/** What the message of a failure of the library starts with; the rest is JSON. */
const ERROR_MARK = 'alqontrol-error:';

/** Where a handle keeps what the addon gave for it. */
const NATIVE = Symbol('native');

/** The error to throw for one the addon threw: the library's own, if it is one. */
function convert(error) {
  if (error instanceof Error && error.message.startsWith(ERROR_MARK)) {
    const fields = JSON.parse(error.message.slice(ERROR_MARK.length));
    return new WrapperError(fields.kind, fields.message, fields.line, fields.column, fields.detail);
  }
  return error;
}

/**
 * Something the library keeps. It is freed when it is closed, or when nothing holds it any
 * more; closing it twice is safe, and one that is closed cannot be passed on.
 */
class AlqHandle {
  constructor(native) {
    if (!(native instanceof addon.NativeHandle)) {
      throw new TypeError(`a ${new.target.name} is made by a function of the library`);
    }
    this[NATIVE] = native;
  }

  get isClosed() {
    return this[NATIVE].isClosed;
  }

  /** Frees it now, or when the calls that are using it have returned. */
  close() {
    this[NATIVE].close();
  }

  [Symbol.dispose]() {
    this.close();
  }
}

/** What the addon takes for a handle: null for none, and nothing but a handle of the type. */
function unwrap(handle, type, name) {
  if (handle === null || handle === undefined) {
    return null;
  }
  if (!(handle instanceof type)) {
    throw new TypeError(`${name} is not a ${type.name}`);
  }
  return handle[NATIVE];
}

const { LibraryError: WrapperError } = require('../../dist/errors.js');

const AlqEntanglement = Object.freeze({
  REVERSE_LINEAR: 0,
  LINEAR: 1,
  CIRCULAR: 2,
  FULL: 3,
});

const AlqJobStatus = Object.freeze({
  QUEUED: 0,
  RUNNING: 1,
  DONE: 2,
  CANCELLED: 3,
  FAILED: 4,
});

const AlqStatus = Object.freeze({
  OK: 0,
  CONNECTION_ERROR: 1,
  TIMEOUT: 2,
  BACKEND_ERROR: 4,
  UNSUPPORTED: 5,
  INVALID_INPUT: 6,
  INTERNAL_ERROR: 7,
});

const AlqTheme = Object.freeze({
  LIGHT: 0,
  DARK: 1,
});

class AlqBackend extends AlqHandle {}

class AlqBackends extends AlqHandle {}

class AlqCircuits extends AlqHandle {}

class AlqCounts extends AlqHandle {}

class AlqDrawOptions extends AlqHandle {}

class AlqFittedCircuit extends AlqHandle {}

class AlqGradient extends AlqHandle {}

class AlqHistogramOptions extends AlqHandle {}

class AlqInstructions extends AlqHandle {}

class AlqJob extends AlqHandle {}

class AlqJobResult extends AlqHandle {}

class AlqLatexOptions extends AlqHandle {}

class AlqMeasuredBits extends AlqHandle {}

class AlqMeasuredState extends AlqHandle {}

class AlqNoiseModel extends AlqHandle {}

class AlqProvider extends AlqHandle {}

class AlqQuantumCircuit extends AlqHandle {}

class AlqRunOptions extends AlqHandle {}

class AlqSimulationOptions extends AlqHandle {}

class AlqSimulationResult extends AlqHandle {}

class AlqSparsePauliOp extends AlqHandle {}

class AlqStatevector extends AlqHandle {
  constructor(native) {
    super(native);
    native.tellMemory();
  }
}

class AlqSvgOptions extends AlqHandle {}

class AlqTarget extends AlqHandle {}

class AlqTranspileOptions extends AlqHandle {}

function adder(numStateQubits) {
  try {
    return new AlqQuantumCircuit(addon.alqAdder(numStateQubits));
  } catch (error) {
    throw convert(error);
  }
}

function backendGetInfo(backend) {
  try {
    return addon.alqBackendGetInfo(unwrap(backend, AlqBackend, 'backend'));
  } catch (error) {
    throw convert(error);
  }
}

async function backendGetTarget(backend) {
  try {
    return new AlqTarget(await addon.alqBackendGetTarget(unwrap(backend, AlqBackend, 'backend')));
  } catch (error) {
    throw convert(error);
  }
}

async function backendRun(backend, circuits, options) {
  try {
    return new AlqJob(await addon.alqBackendRun(unwrap(backend, AlqBackend, 'backend'), unwrap(circuits, AlqCircuits, 'circuits'), unwrap(options, AlqRunOptions, 'options')));
  } catch (error) {
    throw convert(error);
  }
}

function backendsGetBackend(backends, index) {
  try {
    return new AlqBackend(addon.alqBackendsGetBackend(unwrap(backends, AlqBackends, 'backends'), index));
  } catch (error) {
    throw convert(error);
  }
}

function backendsGetCount(backends) {
  try {
    return addon.alqBackendsGetCount(unwrap(backends, AlqBackends, 'backends'));
  } catch (error) {
    throw convert(error);
  }
}

function circuitsAdd(circuits, circuit) {
  try {
    return addon.alqCircuitsAdd(unwrap(circuits, AlqCircuits, 'circuits'), unwrap(circuit, AlqQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function circuitsNew() {
  try {
    return new AlqCircuits(addon.alqCircuitsNew());
  } catch (error) {
    throw convert(error);
  }
}

function convertQasm2(qasm) {
  try {
    return addon.alqConvertQasm2(qasm);
  } catch (error) {
    throw convert(error);
  }
}

function countsFromList(keys, values) {
  try {
    return new AlqCounts(addon.alqCountsFromList(keys, values));
  } catch (error) {
    throw convert(error);
  }
}

function countsGet(counts, index) {
  try {
    return addon.alqCountsGet(unwrap(counts, AlqCounts, 'counts'), index);
  } catch (error) {
    throw convert(error);
  }
}

function countsGetCount(counts) {
  try {
    return addon.alqCountsGetCount(unwrap(counts, AlqCounts, 'counts'));
  } catch (error) {
    throw convert(error);
  }
}

function draw(circuit, options) {
  try {
    return addon.alqDraw(unwrap(circuit, AlqQuantumCircuit, 'circuit'), unwrap(options, AlqDrawOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

function drawHistogramSvg(counts, options) {
  try {
    return addon.alqDrawHistogramSvg(unwrap(counts, AlqCounts, 'counts'), unwrap(options, AlqHistogramOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

function drawLatex(circuit, options) {
  try {
    return addon.alqDrawLatex(unwrap(circuit, AlqQuantumCircuit, 'circuit'), unwrap(options, AlqLatexOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

function drawOptionsNew() {
  try {
    return new AlqDrawOptions(addon.alqDrawOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function drawOptionsSetFold(options, fold) {
  try {
    return addon.alqDrawOptionsSetFold(unwrap(options, AlqDrawOptions, 'options'), fold);
  } catch (error) {
    throw convert(error);
  }
}

function drawSvg(circuit, options) {
  try {
    return addon.alqDrawSvg(unwrap(circuit, AlqQuantumCircuit, 'circuit'), unwrap(options, AlqSvgOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

function efficientSu2(numQubits, entanglement, reps) {
  try {
    return new AlqQuantumCircuit(addon.alqEfficientSu2(numQubits, entanglement, reps));
  } catch (error) {
    throw convert(error);
  }
}

async function estimateExpectationValue(circuit, observable, options) {
  try {
    return await addon.alqEstimateExpectationValue(unwrap(circuit, AlqQuantumCircuit, 'circuit'), unwrap(observable, AlqSparsePauliOp, 'observable'), unwrap(options, AlqSimulationOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

function fittedCircuitGetCircuit(fitted) {
  try {
    return new AlqQuantumCircuit(addon.alqFittedCircuitGetCircuit(unwrap(fitted, AlqFittedCircuit, 'fitted')));
  } catch (error) {
    throw convert(error);
  }
}

function fittedCircuitGetFinalLayout(fitted) {
  try {
    return addon.alqFittedCircuitGetFinalLayout(unwrap(fitted, AlqFittedCircuit, 'fitted'));
  } catch (error) {
    throw convert(error);
  }
}

function fittedCircuitGetInitialLayout(fitted) {
  try {
    return addon.alqFittedCircuitGetInitialLayout(unwrap(fitted, AlqFittedCircuit, 'fitted'));
  } catch (error) {
    throw convert(error);
  }
}

function formatQasm(qasm) {
  try {
    return addon.alqFormatQasm(qasm);
  } catch (error) {
    throw convert(error);
  }
}

function getCountsOfShots(circuit, measured) {
  try {
    return new AlqCounts(addon.alqGetCountsOfShots(unwrap(circuit, AlqQuantumCircuit, 'circuit'), unwrap(measured, AlqMeasuredBits, 'measured')));
  } catch (error) {
    throw convert(error);
  }
}

async function getExpectationValue(circuit, observable) {
  try {
    return await addon.alqGetExpectationValue(unwrap(circuit, AlqQuantumCircuit, 'circuit'), unwrap(observable, AlqSparsePauliOp, 'observable'));
  } catch (error) {
    throw convert(error);
  }
}

function getExpectationValueOfCounts(counts, observable) {
  try {
    return addon.alqGetExpectationValueOfCounts(unwrap(counts, AlqCounts, 'counts'), unwrap(observable, AlqSparsePauliOp, 'observable'));
  } catch (error) {
    throw convert(error);
  }
}

async function getGradient(circuit, names, values, observable) {
  try {
    return new AlqGradient(await addon.alqGetGradient(unwrap(circuit, AlqQuantumCircuit, 'circuit'), names, values, unwrap(observable, AlqSparsePauliOp, 'observable')));
  } catch (error) {
    throw convert(error);
  }
}

async function getStatevector(circuit) {
  try {
    return new AlqStatevector(await addon.alqGetStatevector(unwrap(circuit, AlqQuantumCircuit, 'circuit')));
  } catch (error) {
    throw convert(error);
  }
}

function getVersion() {
  try {
    return addon.alqGetVersion();
  } catch (error) {
    throw convert(error);
  }
}

function gradientGetValues(gradient) {
  try {
    return addon.alqGradientGetValues(unwrap(gradient, AlqGradient, 'gradient'));
  } catch (error) {
    throw convert(error);
  }
}

function groverOperator(oracle, statePreparation) {
  try {
    return new AlqQuantumCircuit(addon.alqGroverOperator(unwrap(oracle, AlqQuantumCircuit, 'oracle'), unwrap(statePreparation, AlqQuantumCircuit, 'statePreparation')));
  } catch (error) {
    throw convert(error);
  }
}

function groverOracle(markedStates) {
  try {
    return new AlqQuantumCircuit(addon.alqGroverOracle(markedStates));
  } catch (error) {
    throw convert(error);
  }
}

function histogramOptionsNew() {
  try {
    return new AlqHistogramOptions(addon.alqHistogramOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function histogramOptionsSetScale(options, scale) {
  try {
    return addon.alqHistogramOptionsSetScale(unwrap(options, AlqHistogramOptions, 'options'), scale);
  } catch (error) {
    throw convert(error);
  }
}

function histogramOptionsSetTheme(options, theme) {
  try {
    return addon.alqHistogramOptionsSetTheme(unwrap(options, AlqHistogramOptions, 'options'), theme);
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetClbits(instructions, index) {
  try {
    return addon.alqInstructionsGetClbits(unwrap(instructions, AlqInstructions, 'instructions'), index);
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetConditionClbits(instructions, index) {
  try {
    return addon.alqInstructionsGetConditionClbits(unwrap(instructions, AlqInstructions, 'instructions'), index);
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetConditionValues(instructions, index) {
  try {
    return addon.alqInstructionsGetConditionValues(unwrap(instructions, AlqInstructions, 'instructions'), index);
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetCount(instructions) {
  try {
    return addon.alqInstructionsGetCount(unwrap(instructions, AlqInstructions, 'instructions'));
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetElseBlock(instructions, index) {
  try {
    return new AlqInstructions(addon.alqInstructionsGetElseBlock(unwrap(instructions, AlqInstructions, 'instructions'), index));
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetIfBlock(instructions, index) {
  try {
    return new AlqInstructions(addon.alqInstructionsGetIfBlock(unwrap(instructions, AlqInstructions, 'instructions'), index));
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetName(instructions, index) {
  try {
    return addon.alqInstructionsGetName(unwrap(instructions, AlqInstructions, 'instructions'), index);
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetParams(instructions, index) {
  try {
    return addon.alqInstructionsGetParams(unwrap(instructions, AlqInstructions, 'instructions'), index);
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetQubits(instructions, index) {
  try {
    return addon.alqInstructionsGetQubits(unwrap(instructions, AlqInstructions, 'instructions'), index);
  } catch (error) {
    throw convert(error);
  }
}

async function jobCancel(job) {
  try {
    return await addon.alqJobCancel(unwrap(job, AlqJob, 'job'));
  } catch (error) {
    throw convert(error);
  }
}

function jobGetId(job) {
  try {
    return addon.alqJobGetId(unwrap(job, AlqJob, 'job'));
  } catch (error) {
    throw convert(error);
  }
}

async function jobGetResult(job) {
  try {
    return new AlqJobResult(await addon.alqJobGetResult(unwrap(job, AlqJob, 'job')));
  } catch (error) {
    throw convert(error);
  }
}

async function jobGetStatus(job) {
  try {
    return await addon.alqJobGetStatus(unwrap(job, AlqJob, 'job'));
  } catch (error) {
    throw convert(error);
  }
}

function jobResultGetCircuitCount(result) {
  try {
    return addon.alqJobResultGetCircuitCount(unwrap(result, AlqJobResult, 'result'));
  } catch (error) {
    throw convert(error);
  }
}

function jobResultGetCounts(result, index) {
  try {
    return new AlqCounts(addon.alqJobResultGetCounts(unwrap(result, AlqJobResult, 'result'), index));
  } catch (error) {
    throw convert(error);
  }
}

function jobResultGetShots(result) {
  try {
    return addon.alqJobResultGetShots(unwrap(result, AlqJobResult, 'result'));
  } catch (error) {
    throw convert(error);
  }
}

async function jobWait(job, timeout) {
  try {
    return await addon.alqJobWait(unwrap(job, AlqJob, 'job'), timeout);
  } catch (error) {
    throw convert(error);
  }
}

function latexOptionsNew() {
  try {
    return new AlqLatexOptions(addon.alqLatexOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function latexOptionsSetFold(options, fold) {
  try {
    return addon.alqLatexOptionsSetFold(unwrap(options, AlqLatexOptions, 'options'), fold);
  } catch (error) {
    throw convert(error);
  }
}

function measuredBitsNew() {
  try {
    return new AlqMeasuredBits(addon.alqMeasuredBitsNew());
  } catch (error) {
    throw convert(error);
  }
}

function measuredBitsSet(measured, name, values) {
  try {
    return addon.alqMeasuredBitsSet(unwrap(measured, AlqMeasuredBits, 'measured'), name, values);
  } catch (error) {
    throw convert(error);
  }
}

function measuredStateGetStatevector(measured) {
  try {
    return new AlqStatevector(addon.alqMeasuredStateGetStatevector(unwrap(measured, AlqMeasuredState, 'measured')));
  } catch (error) {
    throw convert(error);
  }
}

function measuredStateGetValue(measured) {
  try {
    return addon.alqMeasuredStateGetValue(unwrap(measured, AlqMeasuredState, 'measured'));
  } catch (error) {
    throw convert(error);
  }
}

function multiplier(numStateQubits) {
  try {
    return new AlqQuantumCircuit(addon.alqMultiplier(numStateQubits));
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelAddLocal(noise, gate, qubits, local) {
  try {
    return addon.alqNoiseModelAddLocal(unwrap(noise, AlqNoiseModel, 'noise'), gate, qubits, unwrap(local, AlqNoiseModel, 'local'));
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelNew() {
  try {
    return new AlqNoiseModel(addon.alqNoiseModelNew());
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetBitFlip(noise, chance) {
  try {
    return addon.alqNoiseModelSetBitFlip(unwrap(noise, AlqNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetDepolarizing(noise, chance) {
  try {
    return addon.alqNoiseModelSetDepolarizing(unwrap(noise, AlqNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetDepolarizingPair(noise, chance) {
  try {
    return addon.alqNoiseModelSetDepolarizingPair(unwrap(noise, AlqNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetDepolarizingTwoQubit(noise, chance) {
  try {
    return addon.alqNoiseModelSetDepolarizingTwoQubit(unwrap(noise, AlqNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetPhaseFlip(noise, chance) {
  try {
    return addon.alqNoiseModelSetPhaseFlip(unwrap(noise, AlqNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetReadout0As1(noise, chance) {
  try {
    return addon.alqNoiseModelSetReadout0As1(unwrap(noise, AlqNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetReadout1As0(noise, chance) {
  try {
    return addon.alqNoiseModelSetReadout1As0(unwrap(noise, AlqNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetRelaxation(noise, t1, t2, gateSeconds) {
  try {
    return addon.alqNoiseModelSetRelaxation(unwrap(noise, AlqNoiseModel, 'noise'), t1, t2, gateSeconds);
  } catch (error) {
    throw convert(error);
  }
}

function optimalNumIterations(numSolutions, numQubits) {
  try {
    return addon.alqOptimalNumIterations(numSolutions, numQubits);
  } catch (error) {
    throw convert(error);
  }
}

function phaseEstimation(numEvaluationQubits, unitary) {
  try {
    return new AlqQuantumCircuit(addon.alqPhaseEstimation(numEvaluationQubits, unwrap(unitary, AlqQuantumCircuit, 'unitary')));
  } catch (error) {
    throw convert(error);
  }
}

function prepareState(amplitudes) {
  try {
    return new AlqQuantumCircuit(addon.alqPrepareState(amplitudes));
  } catch (error) {
    throw convert(error);
  }
}

async function providerGetBackend(provider, name) {
  try {
    return new AlqBackend(await addon.alqProviderGetBackend(unwrap(provider, AlqProvider, 'provider'), name));
  } catch (error) {
    throw convert(error);
  }
}

async function providerGetBackends(provider) {
  try {
    return new AlqBackends(await addon.alqProviderGetBackends(unwrap(provider, AlqProvider, 'provider')));
  } catch (error) {
    throw convert(error);
  }
}

function providerGetForUser(provider, user) {
  try {
    return new AlqProvider(addon.alqProviderGetForUser(unwrap(provider, AlqProvider, 'provider'), user));
  } catch (error) {
    throw convert(error);
  }
}

async function providerGetJob(provider, jobId) {
  try {
    return new AlqJob(await addon.alqProviderGetJob(unwrap(provider, AlqProvider, 'provider'), jobId));
  } catch (error) {
    throw convert(error);
  }
}

function providerNew(url, token) {
  try {
    return new AlqProvider(addon.alqProviderNew(url, token));
  } catch (error) {
    throw convert(error);
  }
}

function providerNewWithKey(url, client, keyFile) {
  try {
    return new AlqProvider(addon.alqProviderNewWithKey(url, client, keyFile));
  } catch (error) {
    throw convert(error);
  }
}

function qaoaAnsatz(costOperator, reps) {
  try {
    return new AlqQuantumCircuit(addon.alqQaoaAnsatz(unwrap(costOperator, AlqSparsePauliOp, 'costOperator'), reps));
  } catch (error) {
    throw convert(error);
  }
}

function qft(numQubits) {
  try {
    return new AlqQuantumCircuit(addon.alqQft(numQubits));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitAddClassicalRegister(circuit, size, name) {
  try {
    return addon.alqQuantumCircuitAddClassicalRegister(unwrap(circuit, AlqQuantumCircuit, 'circuit'), size, name);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitAddQuantumRegister(circuit, size, name) {
  try {
    return addon.alqQuantumCircuitAddQuantumRegister(unwrap(circuit, AlqQuantumCircuit, 'circuit'), size, name);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitAppend(circuit, name, params, qubits) {
  try {
    return addon.alqQuantumCircuitAppend(unwrap(circuit, AlqQuantumCircuit, 'circuit'), name, params, qubits);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitAppendExpressions(circuit, name, params, qubits) {
  try {
    return addon.alqQuantumCircuitAppendExpressions(unwrap(circuit, AlqQuantumCircuit, 'circuit'), name, params, qubits);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitAssignParameters(circuit, names, values) {
  try {
    return new AlqQuantumCircuit(addon.alqQuantumCircuitAssignParameters(unwrap(circuit, AlqQuantumCircuit, 'circuit'), names, values));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitBarrier(circuit, qubits) {
  try {
    return addon.alqQuantumCircuitBarrier(unwrap(circuit, AlqQuantumCircuit, 'circuit'), qubits);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitCompose(circuit, other, qubits, clbits) {
  try {
    return new AlqQuantumCircuit(addon.alqQuantumCircuitCompose(unwrap(circuit, AlqQuantumCircuit, 'circuit'), unwrap(other, AlqQuantumCircuit, 'other'), qubits, clbits));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitControl(circuit, numCtrlQubits) {
  try {
    return new AlqQuantumCircuit(addon.alqQuantumCircuitControl(unwrap(circuit, AlqQuantumCircuit, 'circuit'), numCtrlQubits));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitCopy(circuit) {
  try {
    return new AlqQuantumCircuit(addon.alqQuantumCircuitCopy(unwrap(circuit, AlqQuantumCircuit, 'circuit')));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitCountOps(circuit) {
  try {
    return new AlqCounts(addon.alqQuantumCircuitCountOps(unwrap(circuit, AlqQuantumCircuit, 'circuit')));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitDelay(circuit, duration, qubits, unit) {
  try {
    return addon.alqQuantumCircuitDelay(unwrap(circuit, AlqQuantumCircuit, 'circuit'), duration, qubits, unit);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitDepth(circuit) {
  try {
    return addon.alqQuantumCircuitDepth(unwrap(circuit, AlqQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitFromQasm(qasm) {
  try {
    return new AlqQuantumCircuit(addon.alqQuantumCircuitFromQasm(qasm));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitFromQasmFile(path) {
  try {
    return new AlqQuantumCircuit(addon.alqQuantumCircuitFromQasmFile(path));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetCreg(circuit, index) {
  try {
    return addon.alqQuantumCircuitGetCreg(unwrap(circuit, AlqQuantumCircuit, 'circuit'), index);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetCregCount(circuit) {
  try {
    return addon.alqQuantumCircuitGetCregCount(unwrap(circuit, AlqQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetInstructions(circuit) {
  try {
    return new AlqInstructions(addon.alqQuantumCircuitGetInstructions(unwrap(circuit, AlqQuantumCircuit, 'circuit')));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetParameter(circuit, index) {
  try {
    return addon.alqQuantumCircuitGetParameter(unwrap(circuit, AlqQuantumCircuit, 'circuit'), index);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetParameterCount(circuit) {
  try {
    return addon.alqQuantumCircuitGetParameterCount(unwrap(circuit, AlqQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetQreg(circuit, index) {
  try {
    return addon.alqQuantumCircuitGetQreg(unwrap(circuit, AlqQuantumCircuit, 'circuit'), index);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetQregCount(circuit) {
  try {
    return addon.alqQuantumCircuitGetQregCount(unwrap(circuit, AlqQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitInverse(circuit) {
  try {
    return new AlqQuantumCircuit(addon.alqQuantumCircuitInverse(unwrap(circuit, AlqQuantumCircuit, 'circuit')));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitMeasure(circuit, qubit, clbit) {
  try {
    return addon.alqQuantumCircuitMeasure(unwrap(circuit, AlqQuantumCircuit, 'circuit'), qubit, clbit);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitMeasureAll(circuit) {
  try {
    return addon.alqQuantumCircuitMeasureAll(unwrap(circuit, AlqQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitNew(numQubits, numClbits) {
  try {
    return new AlqQuantumCircuit(addon.alqQuantumCircuitNew(numQubits, numClbits));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitNumClbits(circuit) {
  try {
    return addon.alqQuantumCircuitNumClbits(unwrap(circuit, AlqQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitNumQubits(circuit) {
  try {
    return addon.alqQuantumCircuitNumQubits(unwrap(circuit, AlqQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitPower(circuit, exponent) {
  try {
    return new AlqQuantumCircuit(addon.alqQuantumCircuitPower(unwrap(circuit, AlqQuantumCircuit, 'circuit'), exponent));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitReset(circuit, qubit) {
  try {
    return addon.alqQuantumCircuitReset(unwrap(circuit, AlqQuantumCircuit, 'circuit'), qubit);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitSize(circuit) {
  try {
    return addon.alqQuantumCircuitSize(unwrap(circuit, AlqQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitToQasm(circuit) {
  try {
    return addon.alqQuantumCircuitToQasm(unwrap(circuit, AlqQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function realAmplitudes(numQubits, entanglement, reps) {
  try {
    return new AlqQuantumCircuit(addon.alqRealAmplitudes(numQubits, entanglement, reps));
  } catch (error) {
    throw convert(error);
  }
}

function runOptionsNew() {
  try {
    return new AlqRunOptions(addon.alqRunOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function runOptionsSetShots(options, shots) {
  try {
    return addon.alqRunOptionsSetShots(unwrap(options, AlqRunOptions, 'options'), shots);
  } catch (error) {
    throw convert(error);
  }
}

async function simulate(circuit, options) {
  try {
    return new AlqSimulationResult(await addon.alqSimulate(unwrap(circuit, AlqQuantumCircuit, 'circuit'), unwrap(options, AlqSimulationOptions, 'options')));
  } catch (error) {
    throw convert(error);
  }
}

function simulationOptionsNew() {
  try {
    return new AlqSimulationOptions(addon.alqSimulationOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function simulationOptionsSetMaxQubits(options, maxQubits) {
  try {
    return addon.alqSimulationOptionsSetMaxQubits(unwrap(options, AlqSimulationOptions, 'options'), maxQubits);
  } catch (error) {
    throw convert(error);
  }
}

function simulationOptionsSetNoise(options, noise) {
  try {
    return addon.alqSimulationOptionsSetNoise(unwrap(options, AlqSimulationOptions, 'options'), unwrap(noise, AlqNoiseModel, 'noise'));
  } catch (error) {
    throw convert(error);
  }
}

function simulationOptionsSetSeed(options, seed) {
  try {
    return addon.alqSimulationOptionsSetSeed(unwrap(options, AlqSimulationOptions, 'options'), seed);
  } catch (error) {
    throw convert(error);
  }
}

function simulationOptionsSetShots(options, shots) {
  try {
    return addon.alqSimulationOptionsSetShots(unwrap(options, AlqSimulationOptions, 'options'), shots);
  } catch (error) {
    throw convert(error);
  }
}

function simulationResultGetCounts(result) {
  try {
    return new AlqCounts(addon.alqSimulationResultGetCounts(unwrap(result, AlqSimulationResult, 'result')));
  } catch (error) {
    throw convert(error);
  }
}

function simulationResultGetSeed(result) {
  try {
    return addon.alqSimulationResultGetSeed(unwrap(result, AlqSimulationResult, 'result'));
  } catch (error) {
    throw convert(error);
  }
}

function simulationResultGetShots(result) {
  try {
    return addon.alqSimulationResultGetShots(unwrap(result, AlqSimulationResult, 'result'));
  } catch (error) {
    throw convert(error);
  }
}

function sparsePauliOpCopy(observable) {
  try {
    return new AlqSparsePauliOp(addon.alqSparsePauliOpCopy(unwrap(observable, AlqSparsePauliOp, 'observable')));
  } catch (error) {
    throw convert(error);
  }
}

function sparsePauliOpFromList(labels, coefficients) {
  try {
    return new AlqSparsePauliOp(addon.alqSparsePauliOpFromList(labels, coefficients));
  } catch (error) {
    throw convert(error);
  }
}

function sparsePauliOpGetTerm(observable, index) {
  try {
    return addon.alqSparsePauliOpGetTerm(unwrap(observable, AlqSparsePauliOp, 'observable'), index);
  } catch (error) {
    throw convert(error);
  }
}

function sparsePauliOpGetTermCount(observable) {
  try {
    return addon.alqSparsePauliOpGetTermCount(unwrap(observable, AlqSparsePauliOp, 'observable'));
  } catch (error) {
    throw convert(error);
  }
}

function sparsePauliOpNumQubits(observable) {
  try {
    return addon.alqSparsePauliOpNumQubits(unwrap(observable, AlqSparsePauliOp, 'observable'));
  } catch (error) {
    throw convert(error);
  }
}

async function statevectorEvolve(statevector, circuit) {
  try {
    return new AlqStatevector(await addon.alqStatevectorEvolve(unwrap(statevector, AlqStatevector, 'statevector'), unwrap(circuit, AlqQuantumCircuit, 'circuit')));
  } catch (error) {
    throw convert(error);
  }
}

function statevectorExpectationValue(statevector, observable) {
  try {
    return addon.alqStatevectorExpectationValue(unwrap(statevector, AlqStatevector, 'statevector'), unwrap(observable, AlqSparsePauliOp, 'observable'));
  } catch (error) {
    throw convert(error);
  }
}

function statevectorFromLabel(label) {
  try {
    return new AlqStatevector(addon.alqStatevectorFromLabel(label));
  } catch (error) {
    throw convert(error);
  }
}

function statevectorGetAmplitude(statevector, index) {
  try {
    return addon.alqStatevectorGetAmplitude(unwrap(statevector, AlqStatevector, 'statevector'), index);
  } catch (error) {
    throw convert(error);
  }
}

function statevectorGetAmplitudes(statevector) {
  try {
    return addon.alqStatevectorGetAmplitudes(unwrap(statevector, AlqStatevector, 'statevector'));
  } catch (error) {
    throw convert(error);
  }
}

function statevectorGetMemorySize(statevector) {
  try {
    return addon.alqStatevectorGetMemorySize(unwrap(statevector, AlqStatevector, 'statevector'));
  } catch (error) {
    throw convert(error);
  }
}

function statevectorGetProbabilities(statevector) {
  try {
    return addon.alqStatevectorGetProbabilities(unwrap(statevector, AlqStatevector, 'statevector'));
  } catch (error) {
    throw convert(error);
  }
}

async function statevectorMeasure(statevector, qubits, seed) {
  try {
    return new AlqMeasuredState(await addon.alqStatevectorMeasure(unwrap(statevector, AlqStatevector, 'statevector'), qubits, seed));
  } catch (error) {
    throw convert(error);
  }
}

function statevectorNumQubits(statevector) {
  try {
    return addon.alqStatevectorNumQubits(unwrap(statevector, AlqStatevector, 'statevector'));
  } catch (error) {
    throw convert(error);
  }
}

async function statevectorSampleCounts(statevector, shots, seed) {
  try {
    return new AlqCounts(await addon.alqStatevectorSampleCounts(unwrap(statevector, AlqStatevector, 'statevector'), shots, seed));
  } catch (error) {
    throw convert(error);
  }
}

function svgOptionsNew() {
  try {
    return new AlqSvgOptions(addon.alqSvgOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function svgOptionsSetFold(options, fold) {
  try {
    return addon.alqSvgOptionsSetFold(unwrap(options, AlqSvgOptions, 'options'), fold);
  } catch (error) {
    throw convert(error);
  }
}

function svgOptionsSetScale(options, scale) {
  try {
    return addon.alqSvgOptionsSetScale(unwrap(options, AlqSvgOptions, 'options'), scale);
  } catch (error) {
    throw convert(error);
  }
}

function svgOptionsSetTheme(options, theme) {
  try {
    return addon.alqSvgOptionsSetTheme(unwrap(options, AlqSvgOptions, 'options'), theme);
  } catch (error) {
    throw convert(error);
  }
}

function targetCopy(target) {
  try {
    return new AlqTarget(addon.alqTargetCopy(unwrap(target, AlqTarget, 'target')));
  } catch (error) {
    throw convert(error);
  }
}

function targetFromDeviceConfig(text) {
  try {
    return new AlqTarget(addon.alqTargetFromDeviceConfig(text));
  } catch (error) {
    throw convert(error);
  }
}

function targetGetCoupling(target, index) {
  try {
    return addon.alqTargetGetCoupling(unwrap(target, AlqTarget, 'target'), index);
  } catch (error) {
    throw convert(error);
  }
}

function targetGetCouplingCount(target) {
  try {
    return addon.alqTargetGetCouplingCount(unwrap(target, AlqTarget, 'target'));
  } catch (error) {
    throw convert(error);
  }
}

function targetGetQubits(target) {
  try {
    return addon.alqTargetGetQubits(unwrap(target, AlqTarget, 'target'));
  } catch (error) {
    throw convert(error);
  }
}

function targetNew(numQubits, couplings, basisGates) {
  try {
    return new AlqTarget(addon.alqTargetNew(numQubits, couplings, basisGates));
  } catch (error) {
    throw convert(error);
  }
}

async function transpile(circuit, target, options) {
  try {
    return new AlqFittedCircuit(await addon.alqTranspile(unwrap(circuit, AlqQuantumCircuit, 'circuit'), unwrap(target, AlqTarget, 'target'), unwrap(options, AlqTranspileOptions, 'options')));
  } catch (error) {
    throw convert(error);
  }
}

function transpileOptionsNew() {
  try {
    return new AlqTranspileOptions(addon.alqTranspileOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function transpileOptionsSetInitialLayout(options, qubits) {
  try {
    return addon.alqTranspileOptionsSetInitialLayout(unwrap(options, AlqTranspileOptions, 'options'), qubits);
  } catch (error) {
    throw convert(error);
  }
}

function transpileOptionsSetOptimizationLevel(options, level) {
  try {
    return addon.alqTranspileOptionsSetOptimizationLevel(unwrap(options, AlqTranspileOptions, 'options'), level);
  } catch (error) {
    throw convert(error);
  }
}

function transpileOptionsSetShouldResetQubits(options, shouldResetQubits) {
  try {
    return addon.alqTranspileOptionsSetShouldResetQubits(unwrap(options, AlqTranspileOptions, 'options'), shouldResetQubits);
  } catch (error) {
    throw convert(error);
  }
}

module.exports = {
  version,
  AlqHandle,
  AlqEntanglement,
  AlqJobStatus,
  AlqStatus,
  AlqTheme,
  AlqBackend,
  AlqBackends,
  AlqCircuits,
  AlqCounts,
  AlqDrawOptions,
  AlqFittedCircuit,
  AlqGradient,
  AlqHistogramOptions,
  AlqInstructions,
  AlqJob,
  AlqJobResult,
  AlqLatexOptions,
  AlqMeasuredBits,
  AlqMeasuredState,
  AlqNoiseModel,
  AlqProvider,
  AlqQuantumCircuit,
  AlqRunOptions,
  AlqSimulationOptions,
  AlqSimulationResult,
  AlqSparsePauliOp,
  AlqStatevector,
  AlqSvgOptions,
  AlqTarget,
  AlqTranspileOptions,
  adder,
  backendGetInfo,
  backendGetTarget,
  backendRun,
  backendsGetBackend,
  backendsGetCount,
  circuitsAdd,
  circuitsNew,
  convertQasm2,
  countsFromList,
  countsGet,
  countsGetCount,
  draw,
  drawHistogramSvg,
  drawLatex,
  drawOptionsNew,
  drawOptionsSetFold,
  drawSvg,
  efficientSu2,
  estimateExpectationValue,
  fittedCircuitGetCircuit,
  fittedCircuitGetFinalLayout,
  fittedCircuitGetInitialLayout,
  formatQasm,
  getCountsOfShots,
  getExpectationValue,
  getExpectationValueOfCounts,
  getGradient,
  getStatevector,
  getVersion,
  gradientGetValues,
  groverOperator,
  groverOracle,
  histogramOptionsNew,
  histogramOptionsSetScale,
  histogramOptionsSetTheme,
  instructionsGetClbits,
  instructionsGetConditionClbits,
  instructionsGetConditionValues,
  instructionsGetCount,
  instructionsGetElseBlock,
  instructionsGetIfBlock,
  instructionsGetName,
  instructionsGetParams,
  instructionsGetQubits,
  jobCancel,
  jobGetId,
  jobGetResult,
  jobGetStatus,
  jobResultGetCircuitCount,
  jobResultGetCounts,
  jobResultGetShots,
  jobWait,
  latexOptionsNew,
  latexOptionsSetFold,
  measuredBitsNew,
  measuredBitsSet,
  measuredStateGetStatevector,
  measuredStateGetValue,
  multiplier,
  noiseModelAddLocal,
  noiseModelNew,
  noiseModelSetBitFlip,
  noiseModelSetDepolarizing,
  noiseModelSetDepolarizingPair,
  noiseModelSetDepolarizingTwoQubit,
  noiseModelSetPhaseFlip,
  noiseModelSetReadout0As1,
  noiseModelSetReadout1As0,
  noiseModelSetRelaxation,
  optimalNumIterations,
  phaseEstimation,
  prepareState,
  providerGetBackend,
  providerGetBackends,
  providerGetForUser,
  providerGetJob,
  providerNew,
  providerNewWithKey,
  qaoaAnsatz,
  qft,
  quantumCircuitAddClassicalRegister,
  quantumCircuitAddQuantumRegister,
  quantumCircuitAppend,
  quantumCircuitAppendExpressions,
  quantumCircuitAssignParameters,
  quantumCircuitBarrier,
  quantumCircuitCompose,
  quantumCircuitControl,
  quantumCircuitCopy,
  quantumCircuitCountOps,
  quantumCircuitDelay,
  quantumCircuitDepth,
  quantumCircuitFromQasm,
  quantumCircuitFromQasmFile,
  quantumCircuitGetCreg,
  quantumCircuitGetCregCount,
  quantumCircuitGetInstructions,
  quantumCircuitGetParameter,
  quantumCircuitGetParameterCount,
  quantumCircuitGetQreg,
  quantumCircuitGetQregCount,
  quantumCircuitInverse,
  quantumCircuitMeasure,
  quantumCircuitMeasureAll,
  quantumCircuitNew,
  quantumCircuitNumClbits,
  quantumCircuitNumQubits,
  quantumCircuitPower,
  quantumCircuitReset,
  quantumCircuitSize,
  quantumCircuitToQasm,
  realAmplitudes,
  runOptionsNew,
  runOptionsSetShots,
  simulate,
  simulationOptionsNew,
  simulationOptionsSetMaxQubits,
  simulationOptionsSetNoise,
  simulationOptionsSetSeed,
  simulationOptionsSetShots,
  simulationResultGetCounts,
  simulationResultGetSeed,
  simulationResultGetShots,
  sparsePauliOpCopy,
  sparsePauliOpFromList,
  sparsePauliOpGetTerm,
  sparsePauliOpGetTermCount,
  sparsePauliOpNumQubits,
  statevectorEvolve,
  statevectorExpectationValue,
  statevectorFromLabel,
  statevectorGetAmplitude,
  statevectorGetAmplitudes,
  statevectorGetMemorySize,
  statevectorGetProbabilities,
  statevectorMeasure,
  statevectorNumQubits,
  statevectorSampleCounts,
  svgOptionsNew,
  svgOptionsSetFold,
  svgOptionsSetScale,
  svgOptionsSetTheme,
  targetCopy,
  targetFromDeviceConfig,
  targetGetCoupling,
  targetGetCouplingCount,
  targetGetQubits,
  targetNew,
  transpile,
  transpileOptionsNew,
  transpileOptionsSetInitialLayout,
  transpileOptionsSetOptimizationLevel,
  transpileOptionsSetShouldResetQubits,
};
