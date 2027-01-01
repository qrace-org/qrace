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
//
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

'use strict';

const { join } = require('node:path');

/** The version of the library this was generated from. */
const version = '2027.1.2';

/**
 * The addon: the file the environment variable QRACE_ADDON names, or else
 * qrace.node beside this file.
 */
function loadAddon() {
  const path = process.env.QRACE_ADDON ?? join(__dirname, 'qrace.node');
  const loaded = { exports: {} };
  process.dlopen(loaded, path);
  return loaded.exports;
}

const addon = loadAddon();

/** What the message of a failure of the library starts with; the rest is JSON. */
const ERROR_MARK = 'qrace-error:';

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
class QraceHandle {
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

const QraceEntanglement = Object.freeze({
  REVERSE_LINEAR: 0,
  LINEAR: 1,
  CIRCULAR: 2,
  FULL: 3,
});

const QraceJobStatus = Object.freeze({
  QUEUED: 0,
  RUNNING: 1,
  DONE: 2,
  CANCELLED: 3,
  FAILED: 4,
});

const QraceMeasLevel = Object.freeze({
  RAW: 0,
  KERNELED: 1,
  CLASSIFIED: 2,
});

const QraceMeasReturnType = Object.freeze({
  SINGLE: 0,
  AVERAGE: 1,
});

const QraceRequestStatus = Object.freeze({
  PENDING: 0,
  GRANTED: 1,
  DECLINED: 2,
  WITHDRAWN: 3,
});

const QraceStatus = Object.freeze({
  OK: 0,
  CONNECTION_ERROR: 1,
  TIMEOUT: 2,
  BACKEND_ERROR: 4,
  UNSUPPORTED: 5,
  INVALID_INPUT: 6,
  INTERNAL_ERROR: 7,
});

const QraceTheme = Object.freeze({
  LIGHT: 0,
  DARK: 1,
});

class QraceBackend extends QraceHandle {}

class QraceBackends extends QraceHandle {}

class QraceBookings extends QraceHandle {}

class QraceCircuits extends QraceHandle {}

class QraceCounts extends QraceHandle {}

class QraceDrawOptions extends QraceHandle {}

class QraceFittedCircuit extends QraceHandle {}

class QraceGradient extends QraceHandle {}

class QraceHistogramOptions extends QraceHandle {}

class QraceHistogramRuns extends QraceHandle {}

class QraceInstructions extends QraceHandle {}

class QraceJob extends QraceHandle {}

class QraceJobData extends QraceHandle {}

class QraceJobResult extends QraceHandle {}

class QraceLatexOptions extends QraceHandle {}

class QraceMeasuredBits extends QraceHandle {}

class QraceMeasuredState extends QraceHandle {}

class QraceNoiseModel extends QraceHandle {}

class QraceProjects extends QraceHandle {}

class QraceProvider extends QraceHandle {}

class QraceQuantumCircuit extends QraceHandle {}

class QraceRequests extends QraceHandle {}

class QraceRunOptions extends QraceHandle {}

class QraceSimulationOptions extends QraceHandle {}

class QraceSimulationResult extends QraceHandle {}

class QraceSparsePauliOp extends QraceHandle {}

class QraceStatevector extends QraceHandle {
  constructor(native) {
    super(native);
    native.tellMemory();
  }
}

class QraceSvgOptions extends QraceHandle {}

class QraceTarget extends QraceHandle {}

class QraceTranspileOptions extends QraceHandle {}

function adder(numStateQubits) {
  try {
    return new QraceQuantumCircuit(addon.qraceAdder(numStateQubits));
  } catch (error) {
    throw convert(error);
  }
}

async function backendCancelBooking(backend, bookingId) {
  try {
    return await addon.qraceBackendCancelBooking(unwrap(backend, QraceBackend, 'backend'), bookingId);
  } catch (error) {
    throw convert(error);
  }
}

async function backendChangeBooking(backend, bookingId, startsAt, endsAt) {
  try {
    return await addon.qraceBackendChangeBooking(unwrap(backend, QraceBackend, 'backend'), bookingId, startsAt, endsAt);
  } catch (error) {
    throw convert(error);
  }
}

async function backendCreateBooking(backend, startsAt, endsAt) {
  try {
    return await addon.qraceBackendCreateBooking(unwrap(backend, QraceBackend, 'backend'), startsAt, endsAt);
  } catch (error) {
    throw convert(error);
  }
}

async function backendGetBookingRules(backend) {
  try {
    return await addon.qraceBackendGetBookingRules(unwrap(backend, QraceBackend, 'backend'));
  } catch (error) {
    throw convert(error);
  }
}

async function backendGetBookings(backend) {
  try {
    return new QraceBookings(await addon.qraceBackendGetBookings(unwrap(backend, QraceBackend, 'backend')));
  } catch (error) {
    throw convert(error);
  }
}

function backendGetInfo(backend) {
  try {
    return addon.qraceBackendGetInfo(unwrap(backend, QraceBackend, 'backend'));
  } catch (error) {
    throw convert(error);
  }
}

async function backendGetMyBookings(backend) {
  try {
    return new QraceBookings(await addon.qraceBackendGetMyBookings(unwrap(backend, QraceBackend, 'backend')));
  } catch (error) {
    throw convert(error);
  }
}

async function backendGetTarget(backend) {
  try {
    return new QraceTarget(await addon.qraceBackendGetTarget(unwrap(backend, QraceBackend, 'backend')));
  } catch (error) {
    throw convert(error);
  }
}

async function backendRun(backend, circuits, options) {
  try {
    return new QraceJob(await addon.qraceBackendRun(unwrap(backend, QraceBackend, 'backend'), unwrap(circuits, QraceCircuits, 'circuits'), unwrap(options, QraceRunOptions, 'options')));
  } catch (error) {
    throw convert(error);
  }
}

function backendsGetBackend(backends, index) {
  try {
    return new QraceBackend(addon.qraceBackendsGetBackend(unwrap(backends, QraceBackends, 'backends'), index));
  } catch (error) {
    throw convert(error);
  }
}

function backendsGetCount(backends) {
  try {
    return addon.qraceBackendsGetCount(unwrap(backends, QraceBackends, 'backends'));
  } catch (error) {
    throw convert(error);
  }
}

function bookingsGetBooking(bookings, index) {
  try {
    return addon.qraceBookingsGetBooking(unwrap(bookings, QraceBookings, 'bookings'), index);
  } catch (error) {
    throw convert(error);
  }
}

function bookingsGetCount(bookings) {
  try {
    return addon.qraceBookingsGetCount(unwrap(bookings, QraceBookings, 'bookings'));
  } catch (error) {
    throw convert(error);
  }
}

function circuitsAdd(circuits, circuit) {
  try {
    return addon.qraceCircuitsAdd(unwrap(circuits, QraceCircuits, 'circuits'), unwrap(circuit, QraceQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function circuitsNew() {
  try {
    return new QraceCircuits(addon.qraceCircuitsNew());
  } catch (error) {
    throw convert(error);
  }
}

function convertQasm2(qasm) {
  try {
    return addon.qraceConvertQasm2(qasm);
  } catch (error) {
    throw convert(error);
  }
}

function countsFromList(keys, values) {
  try {
    return new QraceCounts(addon.qraceCountsFromList(keys, values));
  } catch (error) {
    throw convert(error);
  }
}

function countsGet(counts, index) {
  try {
    return addon.qraceCountsGet(unwrap(counts, QraceCounts, 'counts'), index);
  } catch (error) {
    throw convert(error);
  }
}

function countsGetCount(counts) {
  try {
    return addon.qraceCountsGetCount(unwrap(counts, QraceCounts, 'counts'));
  } catch (error) {
    throw convert(error);
  }
}

function draw(circuit, options) {
  try {
    return addon.qraceDraw(unwrap(circuit, QraceQuantumCircuit, 'circuit'), unwrap(options, QraceDrawOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

function drawHistogramOfRunsSvg(runs, options) {
  try {
    return addon.qraceDrawHistogramOfRunsSvg(unwrap(runs, QraceHistogramRuns, 'runs'), unwrap(options, QraceHistogramOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

function drawHistogramSvg(counts, options) {
  try {
    return addon.qraceDrawHistogramSvg(unwrap(counts, QraceCounts, 'counts'), unwrap(options, QraceHistogramOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

function drawLatex(circuit, options) {
  try {
    return addon.qraceDrawLatex(unwrap(circuit, QraceQuantumCircuit, 'circuit'), unwrap(options, QraceLatexOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

function drawOptionsNew() {
  try {
    return new QraceDrawOptions(addon.qraceDrawOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function drawOptionsSetFold(options, fold) {
  try {
    return addon.qraceDrawOptionsSetFold(unwrap(options, QraceDrawOptions, 'options'), fold);
  } catch (error) {
    throw convert(error);
  }
}

function drawSvg(circuit, options) {
  try {
    return addon.qraceDrawSvg(unwrap(circuit, QraceQuantumCircuit, 'circuit'), unwrap(options, QraceSvgOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

function efficientSu2(numQubits, entanglement, reps) {
  try {
    return new QraceQuantumCircuit(addon.qraceEfficientSu2(numQubits, entanglement, reps));
  } catch (error) {
    throw convert(error);
  }
}

async function estimateExpectationValue(circuit, observable, options) {
  try {
    return await addon.qraceEstimateExpectationValue(unwrap(circuit, QraceQuantumCircuit, 'circuit'), unwrap(observable, QraceSparsePauliOp, 'observable'), unwrap(options, QraceSimulationOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

function fittedCircuitGetCircuit(fitted) {
  try {
    return new QraceQuantumCircuit(addon.qraceFittedCircuitGetCircuit(unwrap(fitted, QraceFittedCircuit, 'fitted')));
  } catch (error) {
    throw convert(error);
  }
}

function fittedCircuitGetFinalLayout(fitted) {
  try {
    return addon.qraceFittedCircuitGetFinalLayout(unwrap(fitted, QraceFittedCircuit, 'fitted'));
  } catch (error) {
    throw convert(error);
  }
}

function fittedCircuitGetInitialLayout(fitted) {
  try {
    return addon.qraceFittedCircuitGetInitialLayout(unwrap(fitted, QraceFittedCircuit, 'fitted'));
  } catch (error) {
    throw convert(error);
  }
}

function formatQasm(qasm) {
  try {
    return addon.qraceFormatQasm(qasm);
  } catch (error) {
    throw convert(error);
  }
}

function getCountsOfShots(circuit, measured) {
  try {
    return new QraceCounts(addon.qraceGetCountsOfShots(unwrap(circuit, QraceQuantumCircuit, 'circuit'), unwrap(measured, QraceMeasuredBits, 'measured')));
  } catch (error) {
    throw convert(error);
  }
}

async function getExpectationValue(circuit, observable) {
  try {
    return await addon.qraceGetExpectationValue(unwrap(circuit, QraceQuantumCircuit, 'circuit'), unwrap(observable, QraceSparsePauliOp, 'observable'));
  } catch (error) {
    throw convert(error);
  }
}

function getExpectationValueOfCounts(counts, observable) {
  try {
    return addon.qraceGetExpectationValueOfCounts(unwrap(counts, QraceCounts, 'counts'), unwrap(observable, QraceSparsePauliOp, 'observable'));
  } catch (error) {
    throw convert(error);
  }
}

async function getGradient(circuit, names, values, observable) {
  try {
    return new QraceGradient(await addon.qraceGetGradient(unwrap(circuit, QraceQuantumCircuit, 'circuit'), names, values, unwrap(observable, QraceSparsePauliOp, 'observable')));
  } catch (error) {
    throw convert(error);
  }
}

async function getStatevector(circuit) {
  try {
    return new QraceStatevector(await addon.qraceGetStatevector(unwrap(circuit, QraceQuantumCircuit, 'circuit')));
  } catch (error) {
    throw convert(error);
  }
}

function getVersion() {
  try {
    return addon.qraceGetVersion();
  } catch (error) {
    throw convert(error);
  }
}

function gradientGetValues(gradient) {
  try {
    return addon.qraceGradientGetValues(unwrap(gradient, QraceGradient, 'gradient'));
  } catch (error) {
    throw convert(error);
  }
}

function groverOperator(oracle, statePreparation) {
  try {
    return new QraceQuantumCircuit(addon.qraceGroverOperator(unwrap(oracle, QraceQuantumCircuit, 'oracle'), unwrap(statePreparation, QraceQuantumCircuit, 'statePreparation')));
  } catch (error) {
    throw convert(error);
  }
}

function groverOracle(markedStates) {
  try {
    return new QraceQuantumCircuit(addon.qraceGroverOracle(markedStates));
  } catch (error) {
    throw convert(error);
  }
}

function histogramOptionsNew() {
  try {
    return new QraceHistogramOptions(addon.qraceHistogramOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function histogramOptionsSetScale(options, scale) {
  try {
    return addon.qraceHistogramOptionsSetScale(unwrap(options, QraceHistogramOptions, 'options'), scale);
  } catch (error) {
    throw convert(error);
  }
}

function histogramOptionsSetShouldShowProbabilities(options, shouldShowProbabilities) {
  try {
    return addon.qraceHistogramOptionsSetShouldShowProbabilities(unwrap(options, QraceHistogramOptions, 'options'), shouldShowProbabilities);
  } catch (error) {
    throw convert(error);
  }
}

function histogramOptionsSetTheme(options, theme) {
  try {
    return addon.qraceHistogramOptionsSetTheme(unwrap(options, QraceHistogramOptions, 'options'), theme);
  } catch (error) {
    throw convert(error);
  }
}

function histogramRunsAdd(runs, name, counts) {
  try {
    return addon.qraceHistogramRunsAdd(unwrap(runs, QraceHistogramRuns, 'runs'), name, unwrap(counts, QraceCounts, 'counts'));
  } catch (error) {
    throw convert(error);
  }
}

function histogramRunsNew() {
  try {
    return new QraceHistogramRuns(addon.qraceHistogramRunsNew());
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetClbits(instructions, index) {
  try {
    return addon.qraceInstructionsGetClbits(unwrap(instructions, QraceInstructions, 'instructions'), index);
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetConditionClbits(instructions, index) {
  try {
    return addon.qraceInstructionsGetConditionClbits(unwrap(instructions, QraceInstructions, 'instructions'), index);
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetConditionValues(instructions, index) {
  try {
    return addon.qraceInstructionsGetConditionValues(unwrap(instructions, QraceInstructions, 'instructions'), index);
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetCount(instructions) {
  try {
    return addon.qraceInstructionsGetCount(unwrap(instructions, QraceInstructions, 'instructions'));
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetElseBlock(instructions, index) {
  try {
    return new QraceInstructions(addon.qraceInstructionsGetElseBlock(unwrap(instructions, QraceInstructions, 'instructions'), index));
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetIfBlock(instructions, index) {
  try {
    return new QraceInstructions(addon.qraceInstructionsGetIfBlock(unwrap(instructions, QraceInstructions, 'instructions'), index));
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetName(instructions, index) {
  try {
    return addon.qraceInstructionsGetName(unwrap(instructions, QraceInstructions, 'instructions'), index);
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetParams(instructions, index) {
  try {
    return addon.qraceInstructionsGetParams(unwrap(instructions, QraceInstructions, 'instructions'), index);
  } catch (error) {
    throw convert(error);
  }
}

function instructionsGetQubits(instructions, index) {
  try {
    return addon.qraceInstructionsGetQubits(unwrap(instructions, QraceInstructions, 'instructions'), index);
  } catch (error) {
    throw convert(error);
  }
}

async function jobCancel(job) {
  try {
    return await addon.qraceJobCancel(unwrap(job, QraceJob, 'job'));
  } catch (error) {
    throw convert(error);
  }
}

function jobDataGetInfo(data) {
  try {
    return addon.qraceJobDataGetInfo(unwrap(data, QraceJobData, 'data'));
  } catch (error) {
    throw convert(error);
  }
}

function jobDataGetMeasurement(data, index) {
  try {
    return addon.qraceJobDataGetMeasurement(unwrap(data, QraceJobData, 'data'), index);
  } catch (error) {
    throw convert(error);
  }
}

function jobDataGetPoints(data, index) {
  try {
    return addon.qraceJobDataGetPoints(unwrap(data, QraceJobData, 'data'), index);
  } catch (error) {
    throw convert(error);
  }
}

async function jobDataRead(path) {
  try {
    return new QraceJobData(await addon.qraceJobDataRead(path));
  } catch (error) {
    throw convert(error);
  }
}

async function jobGetData(job) {
  try {
    return new QraceJobData(await addon.qraceJobGetData(unwrap(job, QraceJob, 'job')));
  } catch (error) {
    throw convert(error);
  }
}

function jobGetId(job) {
  try {
    return addon.qraceJobGetId(unwrap(job, QraceJob, 'job'));
  } catch (error) {
    throw convert(error);
  }
}

async function jobGetResult(job) {
  try {
    return new QraceJobResult(await addon.qraceJobGetResult(unwrap(job, QraceJob, 'job')));
  } catch (error) {
    throw convert(error);
  }
}

async function jobGetStatus(job) {
  try {
    return await addon.qraceJobGetStatus(unwrap(job, QraceJob, 'job'));
  } catch (error) {
    throw convert(error);
  }
}

function jobResultGetCircuitCount(result) {
  try {
    return addon.qraceJobResultGetCircuitCount(unwrap(result, QraceJobResult, 'result'));
  } catch (error) {
    throw convert(error);
  }
}

function jobResultGetCounts(result, index) {
  try {
    return new QraceCounts(addon.qraceJobResultGetCounts(unwrap(result, QraceJobResult, 'result'), index));
  } catch (error) {
    throw convert(error);
  }
}

function jobResultGetMeasLevel(result) {
  try {
    return addon.qraceJobResultGetMeasLevel(unwrap(result, QraceJobResult, 'result'));
  } catch (error) {
    throw convert(error);
  }
}

function jobResultGetMeasuredBitCount(result, index) {
  try {
    return addon.qraceJobResultGetMeasuredBitCount(unwrap(result, QraceJobResult, 'result'), index);
  } catch (error) {
    throw convert(error);
  }
}

function jobResultGetMemory(result, index) {
  try {
    return addon.qraceJobResultGetMemory(unwrap(result, QraceJobResult, 'result'), index);
  } catch (error) {
    throw convert(error);
  }
}

function jobResultGetPoints(result, index, measuredBit) {
  try {
    return addon.qraceJobResultGetPoints(unwrap(result, QraceJobResult, 'result'), index, measuredBit);
  } catch (error) {
    throw convert(error);
  }
}

function jobResultGetShots(result) {
  try {
    return addon.qraceJobResultGetShots(unwrap(result, QraceJobResult, 'result'));
  } catch (error) {
    throw convert(error);
  }
}

async function jobSaveData(job, path) {
  try {
    return await addon.qraceJobSaveData(unwrap(job, QraceJob, 'job'), path);
  } catch (error) {
    throw convert(error);
  }
}

async function jobWait(job, timeout) {
  try {
    return await addon.qraceJobWait(unwrap(job, QraceJob, 'job'), timeout);
  } catch (error) {
    throw convert(error);
  }
}

function latexOptionsNew() {
  try {
    return new QraceLatexOptions(addon.qraceLatexOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function latexOptionsSetFold(options, fold) {
  try {
    return addon.qraceLatexOptionsSetFold(unwrap(options, QraceLatexOptions, 'options'), fold);
  } catch (error) {
    throw convert(error);
  }
}

function measuredBitsNew() {
  try {
    return new QraceMeasuredBits(addon.qraceMeasuredBitsNew());
  } catch (error) {
    throw convert(error);
  }
}

function measuredBitsSet(measured, name, values) {
  try {
    return addon.qraceMeasuredBitsSet(unwrap(measured, QraceMeasuredBits, 'measured'), name, values);
  } catch (error) {
    throw convert(error);
  }
}

function measuredStateGetStatevector(measured) {
  try {
    return new QraceStatevector(addon.qraceMeasuredStateGetStatevector(unwrap(measured, QraceMeasuredState, 'measured')));
  } catch (error) {
    throw convert(error);
  }
}

function measuredStateGetValue(measured) {
  try {
    return addon.qraceMeasuredStateGetValue(unwrap(measured, QraceMeasuredState, 'measured'));
  } catch (error) {
    throw convert(error);
  }
}

function multiplier(numStateQubits) {
  try {
    return new QraceQuantumCircuit(addon.qraceMultiplier(numStateQubits));
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelAddLocal(noise, gate, qubits, local) {
  try {
    return addon.qraceNoiseModelAddLocal(unwrap(noise, QraceNoiseModel, 'noise'), gate, qubits, unwrap(local, QraceNoiseModel, 'local'));
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelNew() {
  try {
    return new QraceNoiseModel(addon.qraceNoiseModelNew());
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetBitFlip(noise, chance) {
  try {
    return addon.qraceNoiseModelSetBitFlip(unwrap(noise, QraceNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetDepolarizing(noise, chance) {
  try {
    return addon.qraceNoiseModelSetDepolarizing(unwrap(noise, QraceNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetDepolarizingPair(noise, chance) {
  try {
    return addon.qraceNoiseModelSetDepolarizingPair(unwrap(noise, QraceNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetDepolarizingTwoQubit(noise, chance) {
  try {
    return addon.qraceNoiseModelSetDepolarizingTwoQubit(unwrap(noise, QraceNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetPhaseFlip(noise, chance) {
  try {
    return addon.qraceNoiseModelSetPhaseFlip(unwrap(noise, QraceNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetReadout0As1(noise, chance) {
  try {
    return addon.qraceNoiseModelSetReadout0As1(unwrap(noise, QraceNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetReadout1As0(noise, chance) {
  try {
    return addon.qraceNoiseModelSetReadout1As0(unwrap(noise, QraceNoiseModel, 'noise'), chance);
  } catch (error) {
    throw convert(error);
  }
}

function noiseModelSetRelaxation(noise, t1, t2, gateSeconds) {
  try {
    return addon.qraceNoiseModelSetRelaxation(unwrap(noise, QraceNoiseModel, 'noise'), t1, t2, gateSeconds);
  } catch (error) {
    throw convert(error);
  }
}

function optimalNumIterations(numSolutions, numQubits) {
  try {
    return addon.qraceOptimalNumIterations(numSolutions, numQubits);
  } catch (error) {
    throw convert(error);
  }
}

function phaseEstimation(numEvaluationQubits, unitary) {
  try {
    return new QraceQuantumCircuit(addon.qracePhaseEstimation(numEvaluationQubits, unwrap(unitary, QraceQuantumCircuit, 'unitary')));
  } catch (error) {
    throw convert(error);
  }
}

function prepareState(amplitudes) {
  try {
    return new QraceQuantumCircuit(addon.qracePrepareState(amplitudes));
  } catch (error) {
    throw convert(error);
  }
}

function projectsGetCount(projects) {
  try {
    return addon.qraceProjectsGetCount(unwrap(projects, QraceProjects, 'projects'));
  } catch (error) {
    throw convert(error);
  }
}

function projectsGetProject(projects, index) {
  try {
    return addon.qraceProjectsGetProject(unwrap(projects, QraceProjects, 'projects'), index);
  } catch (error) {
    throw convert(error);
  }
}

async function providerCreateTimeRequest(provider, projectId, qpuSeconds, reason) {
  try {
    return await addon.qraceProviderCreateTimeRequest(unwrap(provider, QraceProvider, 'provider'), projectId, qpuSeconds, reason);
  } catch (error) {
    throw convert(error);
  }
}

async function providerGetBackend(provider, name) {
  try {
    return new QraceBackend(await addon.qraceProviderGetBackend(unwrap(provider, QraceProvider, 'provider'), name));
  } catch (error) {
    throw convert(error);
  }
}

async function providerGetBackends(provider) {
  try {
    return new QraceBackends(await addon.qraceProviderGetBackends(unwrap(provider, QraceProvider, 'provider')));
  } catch (error) {
    throw convert(error);
  }
}

function providerGetForUser(provider, user) {
  try {
    return new QraceProvider(addon.qraceProviderGetForUser(unwrap(provider, QraceProvider, 'provider'), user));
  } catch (error) {
    throw convert(error);
  }
}

async function providerGetJob(provider, jobId) {
  try {
    return new QraceJob(await addon.qraceProviderGetJob(unwrap(provider, QraceProvider, 'provider'), jobId));
  } catch (error) {
    throw convert(error);
  }
}

async function providerGetProjects(provider) {
  try {
    return new QraceProjects(await addon.qraceProviderGetProjects(unwrap(provider, QraceProvider, 'provider')));
  } catch (error) {
    throw convert(error);
  }
}

async function providerGetRequests(provider) {
  try {
    return new QraceRequests(await addon.qraceProviderGetRequests(unwrap(provider, QraceProvider, 'provider')));
  } catch (error) {
    throw convert(error);
  }
}

function providerNew(url, token) {
  try {
    return new QraceProvider(addon.qraceProviderNew(url, token));
  } catch (error) {
    throw convert(error);
  }
}

function providerNewWithKey(url, client, keyFile) {
  try {
    return new QraceProvider(addon.qraceProviderNewWithKey(url, client, keyFile));
  } catch (error) {
    throw convert(error);
  }
}

function qaoaAnsatz(costOperator, reps) {
  try {
    return new QraceQuantumCircuit(addon.qraceQaoaAnsatz(unwrap(costOperator, QraceSparsePauliOp, 'costOperator'), reps));
  } catch (error) {
    throw convert(error);
  }
}

function qft(numQubits) {
  try {
    return new QraceQuantumCircuit(addon.qraceQft(numQubits));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitAddClassicalRegister(circuit, size, name) {
  try {
    return addon.qraceQuantumCircuitAddClassicalRegister(unwrap(circuit, QraceQuantumCircuit, 'circuit'), size, name);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitAddQuantumRegister(circuit, size, name) {
  try {
    return addon.qraceQuantumCircuitAddQuantumRegister(unwrap(circuit, QraceQuantumCircuit, 'circuit'), size, name);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitAppend(circuit, name, params, qubits) {
  try {
    return addon.qraceQuantumCircuitAppend(unwrap(circuit, QraceQuantumCircuit, 'circuit'), name, params, qubits);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitAppendExpressions(circuit, name, params, qubits) {
  try {
    return addon.qraceQuantumCircuitAppendExpressions(unwrap(circuit, QraceQuantumCircuit, 'circuit'), name, params, qubits);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitAssignParameters(circuit, names, values) {
  try {
    return new QraceQuantumCircuit(addon.qraceQuantumCircuitAssignParameters(unwrap(circuit, QraceQuantumCircuit, 'circuit'), names, values));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitBarrier(circuit, qubits) {
  try {
    return addon.qraceQuantumCircuitBarrier(unwrap(circuit, QraceQuantumCircuit, 'circuit'), qubits);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitCompose(circuit, other, qubits, clbits) {
  try {
    return new QraceQuantumCircuit(addon.qraceQuantumCircuitCompose(unwrap(circuit, QraceQuantumCircuit, 'circuit'), unwrap(other, QraceQuantumCircuit, 'other'), qubits, clbits));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitControl(circuit, numCtrlQubits) {
  try {
    return new QraceQuantumCircuit(addon.qraceQuantumCircuitControl(unwrap(circuit, QraceQuantumCircuit, 'circuit'), numCtrlQubits));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitCopy(circuit) {
  try {
    return new QraceQuantumCircuit(addon.qraceQuantumCircuitCopy(unwrap(circuit, QraceQuantumCircuit, 'circuit')));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitCountOps(circuit) {
  try {
    return new QraceCounts(addon.qraceQuantumCircuitCountOps(unwrap(circuit, QraceQuantumCircuit, 'circuit')));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitDelay(circuit, duration, qubits, unit) {
  try {
    return addon.qraceQuantumCircuitDelay(unwrap(circuit, QraceQuantumCircuit, 'circuit'), duration, qubits, unit);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitDepth(circuit) {
  try {
    return addon.qraceQuantumCircuitDepth(unwrap(circuit, QraceQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitFromQasm(qasm) {
  try {
    return new QraceQuantumCircuit(addon.qraceQuantumCircuitFromQasm(qasm));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitFromQasmFile(path) {
  try {
    return new QraceQuantumCircuit(addon.qraceQuantumCircuitFromQasmFile(path));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetCreg(circuit, index) {
  try {
    return addon.qraceQuantumCircuitGetCreg(unwrap(circuit, QraceQuantumCircuit, 'circuit'), index);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetCregCount(circuit) {
  try {
    return addon.qraceQuantumCircuitGetCregCount(unwrap(circuit, QraceQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetInstructions(circuit) {
  try {
    return new QraceInstructions(addon.qraceQuantumCircuitGetInstructions(unwrap(circuit, QraceQuantumCircuit, 'circuit')));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetParameter(circuit, index) {
  try {
    return addon.qraceQuantumCircuitGetParameter(unwrap(circuit, QraceQuantumCircuit, 'circuit'), index);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetParameterCount(circuit) {
  try {
    return addon.qraceQuantumCircuitGetParameterCount(unwrap(circuit, QraceQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetQreg(circuit, index) {
  try {
    return addon.qraceQuantumCircuitGetQreg(unwrap(circuit, QraceQuantumCircuit, 'circuit'), index);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitGetQregCount(circuit) {
  try {
    return addon.qraceQuantumCircuitGetQregCount(unwrap(circuit, QraceQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitInverse(circuit) {
  try {
    return new QraceQuantumCircuit(addon.qraceQuantumCircuitInverse(unwrap(circuit, QraceQuantumCircuit, 'circuit')));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitMeasure(circuit, qubit, clbit) {
  try {
    return addon.qraceQuantumCircuitMeasure(unwrap(circuit, QraceQuantumCircuit, 'circuit'), qubit, clbit);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitMeasureAll(circuit) {
  try {
    return addon.qraceQuantumCircuitMeasureAll(unwrap(circuit, QraceQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitNew(numQubits, numClbits) {
  try {
    return new QraceQuantumCircuit(addon.qraceQuantumCircuitNew(numQubits, numClbits));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitNumClbits(circuit) {
  try {
    return addon.qraceQuantumCircuitNumClbits(unwrap(circuit, QraceQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitNumQubits(circuit) {
  try {
    return addon.qraceQuantumCircuitNumQubits(unwrap(circuit, QraceQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitPower(circuit, exponent) {
  try {
    return new QraceQuantumCircuit(addon.qraceQuantumCircuitPower(unwrap(circuit, QraceQuantumCircuit, 'circuit'), exponent));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitReset(circuit, qubit) {
  try {
    return addon.qraceQuantumCircuitReset(unwrap(circuit, QraceQuantumCircuit, 'circuit'), qubit);
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitSize(circuit) {
  try {
    return addon.qraceQuantumCircuitSize(unwrap(circuit, QraceQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function quantumCircuitToQasm(circuit) {
  try {
    return addon.qraceQuantumCircuitToQasm(unwrap(circuit, QraceQuantumCircuit, 'circuit'));
  } catch (error) {
    throw convert(error);
  }
}

function realAmplitudes(numQubits, entanglement, reps) {
  try {
    return new QraceQuantumCircuit(addon.qraceRealAmplitudes(numQubits, entanglement, reps));
  } catch (error) {
    throw convert(error);
  }
}

function requestsGetCount(requests) {
  try {
    return addon.qraceRequestsGetCount(unwrap(requests, QraceRequests, 'requests'));
  } catch (error) {
    throw convert(error);
  }
}

function requestsGetRequest(requests, index) {
  try {
    return addon.qraceRequestsGetRequest(unwrap(requests, QraceRequests, 'requests'), index);
  } catch (error) {
    throw convert(error);
  }
}

function runOptionsNew() {
  try {
    return new QraceRunOptions(addon.qraceRunOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function runOptionsSetMeasLevel(options, measLevel) {
  try {
    return addon.qraceRunOptionsSetMeasLevel(unwrap(options, QraceRunOptions, 'options'), measLevel);
  } catch (error) {
    throw convert(error);
  }
}

function runOptionsSetMeasReturn(options, measReturn) {
  try {
    return addon.qraceRunOptionsSetMeasReturn(unwrap(options, QraceRunOptions, 'options'), measReturn);
  } catch (error) {
    throw convert(error);
  }
}

function runOptionsSetProjectId(options, projectId) {
  try {
    return addon.qraceRunOptionsSetProjectId(unwrap(options, QraceRunOptions, 'options'), projectId);
  } catch (error) {
    throw convert(error);
  }
}

function runOptionsSetShots(options, shots) {
  try {
    return addon.qraceRunOptionsSetShots(unwrap(options, QraceRunOptions, 'options'), shots);
  } catch (error) {
    throw convert(error);
  }
}

async function simulate(circuit, options) {
  try {
    return new QraceSimulationResult(await addon.qraceSimulate(unwrap(circuit, QraceQuantumCircuit, 'circuit'), unwrap(options, QraceSimulationOptions, 'options')));
  } catch (error) {
    throw convert(error);
  }
}

function simulationOptionsNew() {
  try {
    return new QraceSimulationOptions(addon.qraceSimulationOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function simulationOptionsSetMaxQubits(options, maxQubits) {
  try {
    return addon.qraceSimulationOptionsSetMaxQubits(unwrap(options, QraceSimulationOptions, 'options'), maxQubits);
  } catch (error) {
    throw convert(error);
  }
}

function simulationOptionsSetNoise(options, noise) {
  try {
    return addon.qraceSimulationOptionsSetNoise(unwrap(options, QraceSimulationOptions, 'options'), unwrap(noise, QraceNoiseModel, 'noise'));
  } catch (error) {
    throw convert(error);
  }
}

function simulationOptionsSetSeed(options, seed) {
  try {
    return addon.qraceSimulationOptionsSetSeed(unwrap(options, QraceSimulationOptions, 'options'), seed);
  } catch (error) {
    throw convert(error);
  }
}

function simulationOptionsSetShots(options, shots) {
  try {
    return addon.qraceSimulationOptionsSetShots(unwrap(options, QraceSimulationOptions, 'options'), shots);
  } catch (error) {
    throw convert(error);
  }
}

function simulationResultGetCounts(result) {
  try {
    return new QraceCounts(addon.qraceSimulationResultGetCounts(unwrap(result, QraceSimulationResult, 'result')));
  } catch (error) {
    throw convert(error);
  }
}

function simulationResultGetSeed(result) {
  try {
    return addon.qraceSimulationResultGetSeed(unwrap(result, QraceSimulationResult, 'result'));
  } catch (error) {
    throw convert(error);
  }
}

function simulationResultGetShots(result) {
  try {
    return addon.qraceSimulationResultGetShots(unwrap(result, QraceSimulationResult, 'result'));
  } catch (error) {
    throw convert(error);
  }
}

function sparsePauliOpCopy(observable) {
  try {
    return new QraceSparsePauliOp(addon.qraceSparsePauliOpCopy(unwrap(observable, QraceSparsePauliOp, 'observable')));
  } catch (error) {
    throw convert(error);
  }
}

function sparsePauliOpFromList(labels, coefficients) {
  try {
    return new QraceSparsePauliOp(addon.qraceSparsePauliOpFromList(labels, coefficients));
  } catch (error) {
    throw convert(error);
  }
}

function sparsePauliOpGetTerm(observable, index) {
  try {
    return addon.qraceSparsePauliOpGetTerm(unwrap(observable, QraceSparsePauliOp, 'observable'), index);
  } catch (error) {
    throw convert(error);
  }
}

function sparsePauliOpGetTermCount(observable) {
  try {
    return addon.qraceSparsePauliOpGetTermCount(unwrap(observable, QraceSparsePauliOp, 'observable'));
  } catch (error) {
    throw convert(error);
  }
}

function sparsePauliOpNumQubits(observable) {
  try {
    return addon.qraceSparsePauliOpNumQubits(unwrap(observable, QraceSparsePauliOp, 'observable'));
  } catch (error) {
    throw convert(error);
  }
}

async function statevectorEvolve(statevector, circuit) {
  try {
    return new QraceStatevector(await addon.qraceStatevectorEvolve(unwrap(statevector, QraceStatevector, 'statevector'), unwrap(circuit, QraceQuantumCircuit, 'circuit')));
  } catch (error) {
    throw convert(error);
  }
}

function statevectorExpectationValue(statevector, observable) {
  try {
    return addon.qraceStatevectorExpectationValue(unwrap(statevector, QraceStatevector, 'statevector'), unwrap(observable, QraceSparsePauliOp, 'observable'));
  } catch (error) {
    throw convert(error);
  }
}

function statevectorFromLabel(label) {
  try {
    return new QraceStatevector(addon.qraceStatevectorFromLabel(label));
  } catch (error) {
    throw convert(error);
  }
}

function statevectorGetAmplitude(statevector, index) {
  try {
    return addon.qraceStatevectorGetAmplitude(unwrap(statevector, QraceStatevector, 'statevector'), index);
  } catch (error) {
    throw convert(error);
  }
}

function statevectorGetAmplitudes(statevector) {
  try {
    return addon.qraceStatevectorGetAmplitudes(unwrap(statevector, QraceStatevector, 'statevector'));
  } catch (error) {
    throw convert(error);
  }
}

function statevectorGetMemorySize(statevector) {
  try {
    return addon.qraceStatevectorGetMemorySize(unwrap(statevector, QraceStatevector, 'statevector'));
  } catch (error) {
    throw convert(error);
  }
}

function statevectorGetProbabilities(statevector) {
  try {
    return addon.qraceStatevectorGetProbabilities(unwrap(statevector, QraceStatevector, 'statevector'));
  } catch (error) {
    throw convert(error);
  }
}

async function statevectorMeasure(statevector, qubits, seed) {
  try {
    return new QraceMeasuredState(await addon.qraceStatevectorMeasure(unwrap(statevector, QraceStatevector, 'statevector'), qubits, seed));
  } catch (error) {
    throw convert(error);
  }
}

function statevectorNumQubits(statevector) {
  try {
    return addon.qraceStatevectorNumQubits(unwrap(statevector, QraceStatevector, 'statevector'));
  } catch (error) {
    throw convert(error);
  }
}

async function statevectorSampleCounts(statevector, shots, seed) {
  try {
    return new QraceCounts(await addon.qraceStatevectorSampleCounts(unwrap(statevector, QraceStatevector, 'statevector'), shots, seed));
  } catch (error) {
    throw convert(error);
  }
}

function svgOptionsNew() {
  try {
    return new QraceSvgOptions(addon.qraceSvgOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function svgOptionsSetFold(options, fold) {
  try {
    return addon.qraceSvgOptionsSetFold(unwrap(options, QraceSvgOptions, 'options'), fold);
  } catch (error) {
    throw convert(error);
  }
}

function svgOptionsSetScale(options, scale) {
  try {
    return addon.qraceSvgOptionsSetScale(unwrap(options, QraceSvgOptions, 'options'), scale);
  } catch (error) {
    throw convert(error);
  }
}

function svgOptionsSetTheme(options, theme) {
  try {
    return addon.qraceSvgOptionsSetTheme(unwrap(options, QraceSvgOptions, 'options'), theme);
  } catch (error) {
    throw convert(error);
  }
}

function svgOptionsSetWidth(options, width) {
  try {
    return addon.qraceSvgOptionsSetWidth(unwrap(options, QraceSvgOptions, 'options'), width);
  } catch (error) {
    throw convert(error);
  }
}

function targetCopy(target) {
  try {
    return new QraceTarget(addon.qraceTargetCopy(unwrap(target, QraceTarget, 'target')));
  } catch (error) {
    throw convert(error);
  }
}

function targetFromDeviceConfig(text) {
  try {
    return new QraceTarget(addon.qraceTargetFromDeviceConfig(text));
  } catch (error) {
    throw convert(error);
  }
}

function targetGetCoupling(target, index) {
  try {
    return addon.qraceTargetGetCoupling(unwrap(target, QraceTarget, 'target'), index);
  } catch (error) {
    throw convert(error);
  }
}

function targetGetCouplingCount(target) {
  try {
    return addon.qraceTargetGetCouplingCount(unwrap(target, QraceTarget, 'target'));
  } catch (error) {
    throw convert(error);
  }
}

function targetGetQubits(target) {
  try {
    return addon.qraceTargetGetQubits(unwrap(target, QraceTarget, 'target'));
  } catch (error) {
    throw convert(error);
  }
}

function targetNew(numQubits, couplings, basisGates) {
  try {
    return new QraceTarget(addon.qraceTargetNew(numQubits, couplings, basisGates));
  } catch (error) {
    throw convert(error);
  }
}

async function transpile(circuit, target, options) {
  try {
    return new QraceFittedCircuit(await addon.qraceTranspile(unwrap(circuit, QraceQuantumCircuit, 'circuit'), unwrap(target, QraceTarget, 'target'), unwrap(options, QraceTranspileOptions, 'options')));
  } catch (error) {
    throw convert(error);
  }
}

function transpileOptionsNew() {
  try {
    return new QraceTranspileOptions(addon.qraceTranspileOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function transpileOptionsSetInitialLayout(options, qubits) {
  try {
    return addon.qraceTranspileOptionsSetInitialLayout(unwrap(options, QraceTranspileOptions, 'options'), qubits);
  } catch (error) {
    throw convert(error);
  }
}

function transpileOptionsSetOptimizationLevel(options, level) {
  try {
    return addon.qraceTranspileOptionsSetOptimizationLevel(unwrap(options, QraceTranspileOptions, 'options'), level);
  } catch (error) {
    throw convert(error);
  }
}

function transpileOptionsSetShouldResetQubits(options, shouldResetQubits) {
  try {
    return addon.qraceTranspileOptionsSetShouldResetQubits(unwrap(options, QraceTranspileOptions, 'options'), shouldResetQubits);
  } catch (error) {
    throw convert(error);
  }
}

module.exports = {
  version,
  QraceHandle,
  QraceEntanglement,
  QraceJobStatus,
  QraceMeasLevel,
  QraceMeasReturnType,
  QraceRequestStatus,
  QraceStatus,
  QraceTheme,
  QraceBackend,
  QraceBackends,
  QraceBookings,
  QraceCircuits,
  QraceCounts,
  QraceDrawOptions,
  QraceFittedCircuit,
  QraceGradient,
  QraceHistogramOptions,
  QraceHistogramRuns,
  QraceInstructions,
  QraceJob,
  QraceJobData,
  QraceJobResult,
  QraceLatexOptions,
  QraceMeasuredBits,
  QraceMeasuredState,
  QraceNoiseModel,
  QraceProjects,
  QraceProvider,
  QraceQuantumCircuit,
  QraceRequests,
  QraceRunOptions,
  QraceSimulationOptions,
  QraceSimulationResult,
  QraceSparsePauliOp,
  QraceStatevector,
  QraceSvgOptions,
  QraceTarget,
  QraceTranspileOptions,
  adder,
  backendCancelBooking,
  backendChangeBooking,
  backendCreateBooking,
  backendGetBookingRules,
  backendGetBookings,
  backendGetInfo,
  backendGetMyBookings,
  backendGetTarget,
  backendRun,
  backendsGetBackend,
  backendsGetCount,
  bookingsGetBooking,
  bookingsGetCount,
  circuitsAdd,
  circuitsNew,
  convertQasm2,
  countsFromList,
  countsGet,
  countsGetCount,
  draw,
  drawHistogramOfRunsSvg,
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
  histogramOptionsSetShouldShowProbabilities,
  histogramOptionsSetTheme,
  histogramRunsAdd,
  histogramRunsNew,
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
  jobDataGetInfo,
  jobDataGetMeasurement,
  jobDataGetPoints,
  jobDataRead,
  jobGetData,
  jobGetId,
  jobGetResult,
  jobGetStatus,
  jobResultGetCircuitCount,
  jobResultGetCounts,
  jobResultGetMeasLevel,
  jobResultGetMeasuredBitCount,
  jobResultGetMemory,
  jobResultGetPoints,
  jobResultGetShots,
  jobSaveData,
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
  projectsGetCount,
  projectsGetProject,
  providerCreateTimeRequest,
  providerGetBackend,
  providerGetBackends,
  providerGetForUser,
  providerGetJob,
  providerGetProjects,
  providerGetRequests,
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
  requestsGetCount,
  requestsGetRequest,
  runOptionsNew,
  runOptionsSetMeasLevel,
  runOptionsSetMeasReturn,
  runOptionsSetProjectId,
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
  svgOptionsSetWidth,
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
