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
// Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

'use strict';

const { join } = require('node:path');

/** The version of the library this was generated from. */
const version = '2027.1.9';

/**
 * The addon: the file the environment variable QRACE_CONTROL_ADDON names, or else
 * qrace_control.node beside this file.
 */
function loadAddon() {
  const path = process.env.QRACE_CONTROL_ADDON ?? join(__dirname, 'qrace_control.node');
  const loaded = { exports: {} };
  process.dlopen(loaded, path);
  return loaded.exports;
}

const addon = loadAddon();

/** What the message of a failure of the library starts with; the rest is JSON. */
const ERROR_MARK = 'qrace_control-error:';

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
class QraceControlHandle {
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

const SPI_MAX_MODULES = 15;

const QraceControlAcquisitionProtocol = Object.freeze({
  SSB_INTEGRATION_COMPLEX: 0,
  NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION: 1,
  THRESHOLDED_IQ_INTEGRATION: 2,
  TRACE: 3,
  TRIGGER_COUNT: 4,
  THRESHOLDED_TRIGGER_COUNT: 5,
  TIMETAG: 6,
  TIMETAG_TRACE: 7,
});

const QraceControlBinMode = Object.freeze({
  AVERAGE: 0,
  APPEND: 1,
  DISTRIBUTION: 2,
});

const QraceControlFormat = Object.freeze({
  JSON: 0,
  YAML: 1,
  TOML: 2,
});

const QraceControlGate = Object.freeze({
  X: 1,
  Y: 2,
  X90: 3,
  Y90: 4,
  Z: 5,
  Z90: 6,
  S: 7,
  S_DAGGER: 8,
  T: 9,
  T_DAGGER: 10,
  H: 11,
  RESET: 12,
  CZ: 13,
  CNOT: 14,
});

const QraceControlInterpolation = Object.freeze({
  LINEAR: 1,
  NEAREST: 2,
  ZERO: 3,
  SLINEAR: 4,
  QUADRATIC: 5,
  CUBIC: 6,
});

const QraceControlLoopStrategy = Object.freeze({
  REALTIME: 1,
  UNROLLED: 2,
});

const QraceControlModuleParameter = Object.freeze({
  OUTPUT_ATTENUATION: 1,
  INPUT_ATTENUATION: 2,
  INPUT_GAIN: 3,
  DAC_OFFSET: 4,
  OUTPUT_AMPLIFIER_OFFSET: 5,
  INPUT_OFFSET: 6,
  LO_FREQUENCY: 7,
  LO_ENABLED: 8,
});

const QraceControlOutputType = Object.freeze({
  BOOL: 0,
  INT: 1,
  UINT: 2,
  FLOAT: 3,
  ANGLE: 4,
  BIT: 5,
});

const QraceControlOverrideKind = Object.freeze({
  NUMBER: 1,
  TEXT: 2,
  FLAG: 3,
});

const QraceControlReferencePoint = Object.freeze({
  START: 1,
  CENTER: 2,
  END: 3,
});

const QraceControlSequencerStates = Object.freeze({
  IDLE: 0,
  ARMED: 1,
  RUNNING: 2,
  Q1_STOPPED: 3,
  STOPPED: 4,
});

const QraceControlSequencerStatuses = Object.freeze({
  OKAY: 0,
  WARNING: 1,
  ERROR: 2,
});

const QraceControlSpan = Object.freeze({
  SPAN_MAX_UNI: 0,
  SPAN_MAX_BI: 1,
  SPAN_MIN_BI: 2,
  SPAN_4V_UNI: 3,
  SPAN_4V_BI: 4,
  SPAN_8V_UNI: 5,
  SPAN_8V_BI: 6,
  SPAN_2V_BI: 7,
});

const QraceControlSpiModuleType = Object.freeze({
  S4G: 0,
  D5A: 1,
});

const QraceControlStatus = Object.freeze({
  OK: 0,
  CONNECTION_ERROR: 1,
  TIMEOUT: 2,
  PROTOCOL_ERROR: 3,
  INSTRUMENT_ERROR: 4,
  UNSUPPORTED: 5,
  INVALID_INPUT: 6,
  INTERNAL_ERROR: 7,
  STOPPED: 8,
});

const QraceControlTimeRef = Object.freeze({
  START: 1,
  END: 2,
  FIRST: 3,
  TIMESTAMP: 4,
  PORT: 5,
});

const QraceControlTimeSource = Object.freeze({
  FIRST: 1,
  SECOND: 2,
  LAST: 3,
});

const QraceControlTriggerCondition = Object.freeze({
  LESS_THAN: 1,
  GREATER_THAN_EQUAL_TO: 2,
});

const QraceControlTriggerOperator = Object.freeze({
  OR: 1,
  NOR: 2,
  AND: 3,
  NAND: 4,
  XOR: 5,
  XNOR: 6,
});

const QraceControlValuesKind = Object.freeze({
  IQ: 0,
  THRESHOLDED: 1,
  COUNTS: 2,
  DISTRIBUTION: 3,
  TIMES: 4,
  TIME_TRACES: 5,
});

class QraceControlAcquisitions extends QraceControlHandle {}

class QraceControlChannels extends QraceControlHandle {}

class QraceControlClusterInstructions extends QraceControlHandle {}

class QraceControlCompiledInstructions extends QraceControlHandle {}

class QraceControlConversionOptions extends QraceControlHandle {}

class QraceControlDeviceConfig extends QraceControlHandle {}

class QraceControlHardwareConfig extends QraceControlHandle {}

class QraceControlNumbers extends QraceControlHandle {}

class QraceControlOperation extends QraceControlHandle {}

class QraceControlOutputs extends QraceControlHandle {}

class QraceControlQbloxCluster extends QraceControlHandle {}

class QraceControlRampControl extends QraceControlHandle {}

class QraceControlResults extends QraceControlHandle {}

class QraceControlRunControl extends QraceControlHandle {}

class QraceControlSchedule extends QraceControlHandle {}

class QraceControlScheduleBuilder extends QraceControlHandle {}

class QraceControlSequence extends QraceControlHandle {}

class QraceControlSequencerReport extends QraceControlHandle {}

class QraceControlSpiRack extends QraceControlHandle {}

class QraceControlTimedSchedule extends QraceControlHandle {}

function acquisitionsGet(acquisitions, index) {
  try {
    return addon.qraceControlAcquisitionsGet(unwrap(acquisitions, QraceControlAcquisitions, 'acquisitions'), index);
  } catch (error) {
    throw convert(error);
  }
}

function acquisitionsGetCount(acquisitions) {
  try {
    return addon.qraceControlAcquisitionsGetCount(unwrap(acquisitions, QraceControlAcquisitions, 'acquisitions'));
  } catch (error) {
    throw convert(error);
  }
}

function channelsGet(channels) {
  try {
    return addon.qraceControlChannelsGet(unwrap(channels, QraceControlChannels, 'channels'));
  } catch (error) {
    throw convert(error);
  }
}

function clusterInstructionsRead(text, format) {
  try {
    return new QraceControlClusterInstructions(addon.qraceControlClusterInstructionsRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function clusterInstructionsToJson(instructions) {
  try {
    return addon.qraceControlClusterInstructionsToJson(unwrap(instructions, QraceControlClusterInstructions, 'instructions'));
  } catch (error) {
    throw convert(error);
  }
}

async function compile(qasm, device, hardware, repetitions, options) {
  try {
    return new QraceControlCompiledInstructions(await addon.qraceControlCompile(qasm, unwrap(device, QraceControlDeviceConfig, 'device'), unwrap(hardware, QraceControlHardwareConfig, 'hardware'), repetitions, unwrap(options, QraceControlConversionOptions, 'options')));
  } catch (error) {
    throw convert(error);
  }
}

async function compileToDevice(schedule, device) {
  try {
    return new QraceControlTimedSchedule(await addon.qraceControlCompileToDevice(unwrap(schedule, QraceControlSchedule, 'schedule'), unwrap(device, QraceControlDeviceConfig, 'device')));
  } catch (error) {
    throw convert(error);
  }
}

function compiledInstructionsGetCluster(compiled, name) {
  try {
    return new QraceControlClusterInstructions(addon.qraceControlCompiledInstructionsGetCluster(unwrap(compiled, QraceControlCompiledInstructions, 'compiled'), name));
  } catch (error) {
    throw convert(error);
  }
}

function compiledInstructionsGetGeneric(compiled, index) {
  try {
    return addon.qraceControlCompiledInstructionsGetGeneric(unwrap(compiled, QraceControlCompiledInstructions, 'compiled'), index);
  } catch (error) {
    throw convert(error);
  }
}

function compiledInstructionsGetGenericCount(compiled) {
  try {
    return addon.qraceControlCompiledInstructionsGetGenericCount(unwrap(compiled, QraceControlCompiledInstructions, 'compiled'));
  } catch (error) {
    throw convert(error);
  }
}

function compiledInstructionsGetName(compiled, index) {
  try {
    return addon.qraceControlCompiledInstructionsGetName(unwrap(compiled, QraceControlCompiledInstructions, 'compiled'), index);
  } catch (error) {
    throw convert(error);
  }
}

function compiledInstructionsGetNameCount(compiled) {
  try {
    return addon.qraceControlCompiledInstructionsGetNameCount(unwrap(compiled, QraceControlCompiledInstructions, 'compiled'));
  } catch (error) {
    throw convert(error);
  }
}

function compiledInstructionsToJson(compiled) {
  try {
    return addon.qraceControlCompiledInstructionsToJson(unwrap(compiled, QraceControlCompiledInstructions, 'compiled'));
  } catch (error) {
    throw convert(error);
  }
}

async function computeOutputs(qasm, options, results, repetitions) {
  try {
    return new QraceControlOutputs(await addon.qraceControlComputeOutputs(qasm, unwrap(options, QraceControlConversionOptions, 'options'), results, repetitions));
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsAddBools(options, name, values, dimensions) {
  try {
    return addon.qraceControlConversionOptionsAddBools(unwrap(options, QraceControlConversionOptions, 'options'), name, values, dimensions);
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsAddFloats(options, name, values, dimensions) {
  try {
    return addon.qraceControlConversionOptionsAddFloats(unwrap(options, QraceControlConversionOptions, 'options'), name, values, dimensions);
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsAddInclude(options, name, text) {
  try {
    return addon.qraceControlConversionOptionsAddInclude(unwrap(options, QraceControlConversionOptions, 'options'), name, text);
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsAddIntegers(options, name, values, dimensions) {
  try {
    return addon.qraceControlConversionOptionsAddIntegers(unwrap(options, QraceControlConversionOptions, 'options'), name, values, dimensions);
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsNew() {
  try {
    return new QraceControlConversionOptions(addon.qraceControlConversionOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsSetDevice(options, device) {
  try {
    return addon.qraceControlConversionOptionsSetDevice(unwrap(options, QraceControlConversionOptions, 'options'), unwrap(device, QraceControlDeviceConfig, 'device'));
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsSetLoopStrategy(options, strategy) {
  try {
    return addon.qraceControlConversionOptionsSetLoopStrategy(unwrap(options, QraceControlConversionOptions, 'options'), strategy);
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsSetMaxOperations(options, maxOperations) {
  try {
    return addon.qraceControlConversionOptionsSetMaxOperations(unwrap(options, QraceControlConversionOptions, 'options'), maxOperations);
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsSetTimeStep(options, timeStep) {
  try {
    return addon.qraceControlConversionOptionsSetTimeStep(unwrap(options, QraceControlConversionOptions, 'options'), timeStep);
  } catch (error) {
    throw convert(error);
  }
}

async function convertToSchedule(qasm, options) {
  try {
    return new QraceControlSchedule(await addon.qraceControlConvertToSchedule(qasm, unwrap(options, QraceControlConversionOptions, 'options')));
  } catch (error) {
    throw convert(error);
  }
}

function deviceConfigRead(text, format) {
  try {
    return new QraceControlDeviceConfig(addon.qraceControlDeviceConfigRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function deviceConfigToJson(config) {
  try {
    return addon.qraceControlDeviceConfigToJson(unwrap(config, QraceControlDeviceConfig, 'config'));
  } catch (error) {
    throw convert(error);
  }
}

function getVersion() {
  try {
    return addon.qraceControlGetVersion();
  } catch (error) {
    throw convert(error);
  }
}

function hardwareConfigRead(text, format) {
  try {
    return new QraceControlHardwareConfig(addon.qraceControlHardwareConfigRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function hardwareConfigToJson(config) {
  try {
    return addon.qraceControlHardwareConfigToJson(unwrap(config, QraceControlHardwareConfig, 'config'));
  } catch (error) {
    throw convert(error);
  }
}

function numbersGet(numbers) {
  try {
    return addon.qraceControlNumbersGet(unwrap(numbers, QraceControlNumbers, 'numbers'));
  } catch (error) {
    throw convert(error);
  }
}

function operationConditional(body, labels, operator) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationConditional(unwrap(body, QraceControlOperation, 'body'), labels, operator));
  } catch (error) {
    throw convert(error);
  }
}

function operationConditionalReset(qubit, acqLabel, averageSegmentRepetitions) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationConditionalReset(qubit, acqLabel, averageSegmentRepetitions));
  } catch (error) {
    throw convert(error);
  }
}

function operationDragPulse(amplitude, beta, duration, port, clock, sigma, phase) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationDragPulse(amplitude, beta, duration, port, clock, sigma, phase));
  } catch (error) {
    throw convert(error);
  }
}

function operationGate(gate, qubits, overrides) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationGate(gate, qubits, overrides));
  } catch (error) {
    throw convert(error);
  }
}

function operationGaussPulse(amplitude, duration, port, clock, sigma, phase) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationGaussPulse(amplitude, duration, port, clock, sigma, phase));
  } catch (error) {
    throw convert(error);
  }
}

function operationIdlePulse(duration) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationIdlePulse(duration));
  } catch (error) {
    throw convert(error);
  }
}

function operationIqIntegration(port, clock, duration, acqLabel, weightsA, weightsB, averageSegmentRepetitions) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationIqIntegration(port, clock, duration, acqLabel, weightsA, weightsB, averageSegmentRepetitions));
  } catch (error) {
    throw convert(error);
  }
}

function operationLoop(body, repetitions, strategy) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationLoop(unwrap(body, QraceControlOperation, 'body'), repetitions, strategy));
  } catch (error) {
    throw convert(error);
  }
}

function operationMarkerPulse(duration, port, clock, fineStartDelay, fineEndDelay) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationMarkerPulse(duration, port, clock, fineStartDelay, fineEndDelay));
  } catch (error) {
    throw convert(error);
  }
}

function operationMeasure(qubits, acqLabel, acqProtocol, averageSegmentRepetitions, feedbackTriggerLabel, overrides) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationMeasure(qubits, acqLabel, acqProtocol, averageSegmentRepetitions, feedbackTriggerLabel, overrides));
  } catch (error) {
    throw convert(error);
  }
}

function operationNumericalPulse(samples, tSamples, port, clock, amplitude, interpolation, phase) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationNumericalPulse(samples, tSamples, port, clock, amplitude, interpolation, phase));
  } catch (error) {
    throw convert(error);
  }
}

function operationRampPulse(amplitude, duration, port, clock, phase) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationRampPulse(amplitude, duration, port, clock, phase));
  } catch (error) {
    throw convert(error);
  }
}

function operationReadClockPhase(clock, reading) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationReadClockPhase(clock, reading));
  } catch (error) {
    throw convert(error);
  }
}

function operationResetClockPhase(clock) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationResetClockPhase(clock));
  } catch (error) {
    throw convert(error);
  }
}

function operationRxy(theta, phi, qubit, overrides) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationRxy(theta, phi, qubit, overrides));
  } catch (error) {
    throw convert(error);
  }
}

function operationRz(theta, qubit, overrides) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationRz(theta, qubit, overrides));
  } catch (error) {
    throw convert(error);
  }
}

function operationSchedule(schedule) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationSchedule(unwrap(schedule, QraceControlSchedule, 'schedule')));
  } catch (error) {
    throw convert(error);
  }
}

function operationSetClockFrequency(clock, frequency) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationSetClockFrequency(clock, frequency));
  } catch (error) {
    throw convert(error);
  }
}

function operationSetClockPhase(phase, clock) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationSetClockPhase(phase, clock));
  } catch (error) {
    throw convert(error);
  }
}

function operationSetClockPhaseByReadings(phase, clock, names, factors) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationSetClockPhaseByReadings(phase, clock, names, factors));
  } catch (error) {
    throw convert(error);
  }
}

function operationShiftClockPhase(phaseShift, clock) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationShiftClockPhase(phaseShift, clock));
  } catch (error) {
    throw convert(error);
  }
}

function operationShiftClockPhaseByReadings(phaseShift, clock, names, factors) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationShiftClockPhaseByReadings(phaseShift, clock, names, factors));
  } catch (error) {
    throw convert(error);
  }
}

function operationSoftSquarePulse(amplitude, duration, port, clock, phase) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationSoftSquarePulse(amplitude, duration, port, clock, phase));
  } catch (error) {
    throw convert(error);
  }
}

function operationSquarePulse(amplitude, duration, port, clock, phase) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationSquarePulse(amplitude, duration, port, clock, phase));
  } catch (error) {
    throw convert(error);
  }
}

function operationStepped(operation, step) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationStepped(unwrap(operation, QraceControlOperation, 'operation'), step));
  } catch (error) {
    throw convert(error);
  }
}

function operationStretchDelay(duration, names, factors) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationStretchDelay(duration, names, factors));
  } catch (error) {
    throw convert(error);
  }
}

function operationSynchronize() {
  try {
    return new QraceControlOperation(addon.qraceControlOperationSynchronize());
  } catch (error) {
    throw convert(error);
  }
}

function operationThresholdedIqIntegration(port, clock, duration, acqLabel, acqRotation, acqThreshold, averageSegmentRepetitions, feedbackTriggerLabel) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationThresholdedIqIntegration(port, clock, duration, acqLabel, acqRotation, acqThreshold, averageSegmentRepetitions, feedbackTriggerLabel));
  } catch (error) {
    throw convert(error);
  }
}

function operationThresholdedTriggerCount(port, clock, duration, threshold, feedbackTriggerCondition, acqLabel, averageSegmentRepetitions, feedbackTriggerLabel) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationThresholdedTriggerCount(port, clock, duration, threshold, feedbackTriggerCondition, acqLabel, averageSegmentRepetitions, feedbackTriggerLabel));
  } catch (error) {
    throw convert(error);
  }
}

function operationTimestamp(port, clock) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationTimestamp(port, clock));
  } catch (error) {
    throw convert(error);
  }
}

function operationTimetag(duration, port, clock, acqLabel, averageSegmentRepetitions, timeSource, timeRef, timeRefPort, fineStartDelay, fineEndDelay) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationTimetag(duration, port, clock, acqLabel, averageSegmentRepetitions, timeSource, timeRef, timeRefPort, fineStartDelay, fineEndDelay));
  } catch (error) {
    throw convert(error);
  }
}

function operationTimetagTrace(duration, port, clock, acqLabel, timeRef, timeRefPort, fineStartDelay, fineEndDelay) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationTimetagTrace(duration, port, clock, acqLabel, timeRef, timeRefPort, fineStartDelay, fineEndDelay));
  } catch (error) {
    throw convert(error);
  }
}

function operationTrace(duration, port, clock, acqLabel) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationTrace(duration, port, clock, acqLabel));
  } catch (error) {
    throw convert(error);
  }
}

function operationTriggerCount(port, clock, duration, acqLabel, averageSegmentRepetitions, fineStartDelay, fineEndDelay) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationTriggerCount(port, clock, duration, acqLabel, averageSegmentRepetitions, fineStartDelay, fineEndDelay));
  } catch (error) {
    throw convert(error);
  }
}

function operationTriggerCountDistribution(port, clock, duration, acqLabel, fineStartDelay, fineEndDelay) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationTriggerCountDistribution(port, clock, duration, acqLabel, fineStartDelay, fineEndDelay));
  } catch (error) {
    throw convert(error);
  }
}

function operationVoltageOffset(offsetPathI, offsetPathQ, port, clock) {
  try {
    return new QraceControlOperation(addon.qraceControlOperationVoltageOffset(offsetPathI, offsetPathQ, port, clock));
  } catch (error) {
    throw convert(error);
  }
}

function outputsGet(outputs, index) {
  try {
    return addon.qraceControlOutputsGet(unwrap(outputs, QraceControlOutputs, 'outputs'), index);
  } catch (error) {
    throw convert(error);
  }
}

function outputsGetCount(outputs) {
  try {
    return addon.qraceControlOutputsGetCount(unwrap(outputs, QraceControlOutputs, 'outputs'));
  } catch (error) {
    throw convert(error);
  }
}

async function qasmInspect(qasm, options) {
  try {
    return await addon.qraceControlQasmInspect(qasm, unwrap(options, QraceControlConversionOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

async function qasmParse(qasm) {
  try {
    return await addon.qraceControlQasmParse(qasm);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxArm(cluster, instructions) {
  try {
    return await addon.qraceControlQbloxArm(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), unwrap(instructions, QraceControlClusterInstructions, 'instructions'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxArmSequencer(cluster, slot, sequencer) {
  try {
    return await addon.qraceControlQbloxArmSequencer(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxCheckErrorQueue(cluster) {
  try {
    return await addon.qraceControlQbloxCheckErrorQueue(unwrap(cluster, QraceControlQbloxCluster, 'cluster'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxCompile(schedule, hardware) {
  try {
    return new QraceControlCompiledInstructions(await addon.qraceControlQbloxCompile(unwrap(schedule, QraceControlTimedSchedule, 'schedule'), unwrap(hardware, QraceControlHardwareConfig, 'hardware')));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxConnect(address, timeoutMs) {
  try {
    return new QraceControlQbloxCluster(await addon.qraceControlQbloxConnect(address, timeoutMs));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxDeleteAcquisitionData(cluster, slot, sequencer) {
  try {
    return await addon.qraceControlQbloxDeleteAcquisitionData(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetAcquisitionChannelMap(cluster, slot, sequencer) {
  try {
    return new QraceControlChannels(await addon.qraceControlQbloxGetAcquisitionChannelMap(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetAcquisitions(cluster, slot, sequencer) {
  try {
    return new QraceControlAcquisitions(await addon.qraceControlQbloxGetAcquisitions(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetChannelMap(cluster, slot, sequencer) {
  try {
    return new QraceControlChannels(await addon.qraceControlQbloxGetChannelMap(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetIdentity(cluster) {
  try {
    return await addon.qraceControlQbloxGetIdentity(unwrap(cluster, QraceControlQbloxCluster, 'cluster'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetIoChannelConfig(cluster, slot, channel) {
  try {
    return await addon.qraceControlQbloxGetIoChannelConfig(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, channel);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetIoChannelScopeData(cluster, slot, channel) {
  try {
    return await addon.qraceControlQbloxGetIoChannelScopeData(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, channel);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetModule(cluster, index) {
  try {
    return await addon.qraceControlQbloxGetModule(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), index);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetModuleCount(cluster) {
  try {
    return await addon.qraceControlQbloxGetModuleCount(unwrap(cluster, QraceControlQbloxCluster, 'cluster'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetModuleParameter(cluster, slot, parameter, index) {
  try {
    return await addon.qraceControlQbloxGetModuleParameter(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, parameter, index);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetResults(cluster, instructions) {
  try {
    return new QraceControlResults(await addon.qraceControlQbloxGetResults(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), unwrap(instructions, QraceControlClusterInstructions, 'instructions')));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetRunControl(cluster) {
  try {
    return new QraceControlRunControl(await addon.qraceControlQbloxGetRunControl(unwrap(cluster, QraceControlQbloxCluster, 'cluster')));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetScopeConfig(cluster, slot) {
  try {
    return await addon.qraceControlQbloxGetScopeConfig(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetSequencerConfig(cluster, slot, sequencer) {
  try {
    return await addon.qraceControlQbloxGetSequencerConfig(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetSequencerStatus(cluster, slot, sequencer) {
  try {
    return new QraceControlSequencerReport(await addon.qraceControlQbloxGetSequencerStatus(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxJoinBits(results, register) {
  try {
    return new QraceControlNumbers(await addon.qraceControlQbloxJoinBits(results, register));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxPrepare(cluster, instructions) {
  try {
    return await addon.qraceControlQbloxPrepare(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), unwrap(instructions, QraceControlClusterInstructions, 'instructions'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxSetAcquisitionChannelMap(cluster, slot, sequencer, map) {
  try {
    return await addon.qraceControlQbloxSetAcquisitionChannelMap(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer, map);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxSetChannelMap(cluster, slot, sequencer, map) {
  try {
    return await addon.qraceControlQbloxSetChannelMap(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer, map);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxSetModuleParameter(cluster, slot, parameter, index, value) {
  try {
    return await addon.qraceControlQbloxSetModuleParameter(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, parameter, index, value);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxSetReferenceSource(cluster, isInternal) {
  try {
    return await addon.qraceControlQbloxSetReferenceSource(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), isInternal);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxStart(cluster, instructions) {
  try {
    return await addon.qraceControlQbloxStart(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), unwrap(instructions, QraceControlClusterInstructions, 'instructions'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxStartAllSequencers(cluster) {
  try {
    return await addon.qraceControlQbloxStartAllSequencers(unwrap(cluster, QraceControlQbloxCluster, 'cluster'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxStartSequencer(cluster, slot, sequencer) {
  try {
    return await addon.qraceControlQbloxStartSequencer(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxStopAllSequencers(cluster) {
  try {
    return await addon.qraceControlQbloxStopAllSequencers(unwrap(cluster, QraceControlQbloxCluster, 'cluster'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxStopSequencer(cluster, slot, sequencer) {
  try {
    return await addon.qraceControlQbloxStopSequencer(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxStoreScopeAcquisition(cluster, slot, sequencer, name) {
  try {
    return await addon.qraceControlQbloxStoreScopeAcquisition(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer, name);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxUpdateIoChannelConfig(cluster, slot, channel, changesJson) {
  try {
    return await addon.qraceControlQbloxUpdateIoChannelConfig(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, channel, changesJson);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxUpdateScopeConfig(cluster, slot, changesJson) {
  try {
    return await addon.qraceControlQbloxUpdateScopeConfig(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, changesJson);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxUpdateSequencerConfig(cluster, slot, sequencer, changesJson) {
  try {
    return await addon.qraceControlQbloxUpdateSequencerConfig(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer, changesJson);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxUploadSequence(cluster, slot, sequencer, sequence) {
  try {
    return await addon.qraceControlQbloxUploadSequence(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer, unwrap(sequence, QraceControlSequence, 'sequence'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxWaitDone(cluster, instructions, timeoutMs) {
  try {
    return await addon.qraceControlQbloxWaitDone(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), unwrap(instructions, QraceControlClusterInstructions, 'instructions'), timeoutMs);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxWaitForSequencer(cluster, slot, sequencer, timeoutMs) {
  try {
    return new QraceControlSequencerReport(await addon.qraceControlQbloxWaitForSequencer(unwrap(cluster, QraceControlQbloxCluster, 'cluster'), slot, sequencer, timeoutMs));
  } catch (error) {
    throw convert(error);
  }
}

function rampControlIsRamping(control) {
  try {
    return addon.qraceControlRampControlIsRamping(unwrap(control, QraceControlRampControl, 'control'));
  } catch (error) {
    throw convert(error);
  }
}

function rampControlStop(control) {
  try {
    return addon.qraceControlRampControlStop(unwrap(control, QraceControlRampControl, 'control'));
  } catch (error) {
    throw convert(error);
  }
}

function resultsGet(results, index) {
  try {
    return addon.qraceControlResultsGet(unwrap(results, QraceControlResults, 'results'), index);
  } catch (error) {
    throw convert(error);
  }
}

function resultsGetCount(results) {
  try {
    return addon.qraceControlResultsGetCount(unwrap(results, QraceControlResults, 'results'));
  } catch (error) {
    throw convert(error);
  }
}

function runControlStop(control) {
  try {
    return addon.qraceControlRunControlStop(unwrap(control, QraceControlRunControl, 'control'));
  } catch (error) {
    throw convert(error);
  }
}

function scheduleBuilderAdd(builder, operation, placement, constraints) {
  try {
    return addon.qraceControlScheduleBuilderAdd(unwrap(builder, QraceControlScheduleBuilder, 'builder'), unwrap(operation, QraceControlOperation, 'operation'), placement, constraints);
  } catch (error) {
    throw convert(error);
  }
}

function scheduleBuilderBuild(builder) {
  try {
    return new QraceControlSchedule(addon.qraceControlScheduleBuilderBuild(unwrap(builder, QraceControlScheduleBuilder, 'builder')));
  } catch (error) {
    throw convert(error);
  }
}

function scheduleBuilderNew(name, repetitions) {
  try {
    return new QraceControlScheduleBuilder(addon.qraceControlScheduleBuilderNew(name, repetitions));
  } catch (error) {
    throw convert(error);
  }
}

function scheduleBuilderSetClock(builder, clock, frequency) {
  try {
    return addon.qraceControlScheduleBuilderSetClock(unwrap(builder, QraceControlScheduleBuilder, 'builder'), clock, frequency);
  } catch (error) {
    throw convert(error);
  }
}

function scheduleBuilderSetDuration(builder, duration) {
  try {
    return addon.qraceControlScheduleBuilderSetDuration(unwrap(builder, QraceControlScheduleBuilder, 'builder'), duration);
  } catch (error) {
    throw convert(error);
  }
}

function scheduleRead(text, format) {
  try {
    return new QraceControlSchedule(addon.qraceControlScheduleRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function scheduleToJson(schedule) {
  try {
    return addon.qraceControlScheduleToJson(unwrap(schedule, QraceControlSchedule, 'schedule'));
  } catch (error) {
    throw convert(error);
  }
}

function scheduleWithRepetitions(schedule, repetitions) {
  try {
    return new QraceControlSchedule(addon.qraceControlScheduleWithRepetitions(unwrap(schedule, QraceControlSchedule, 'schedule'), repetitions));
  } catch (error) {
    throw convert(error);
  }
}

function sequenceNew(program, waveforms, weights, acquisitions) {
  try {
    return new QraceControlSequence(addon.qraceControlSequenceNew(program, waveforms, weights, acquisitions));
  } catch (error) {
    throw convert(error);
  }
}

function sequenceRead(text, format) {
  try {
    return new QraceControlSequence(addon.qraceControlSequenceRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function sequencerReportGet(report) {
  try {
    return addon.qraceControlSequencerReportGet(unwrap(report, QraceControlSequencerReport, 'report'));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackAddCouplers(rack, spiConfig) {
  try {
    return await addon.qraceControlSpiRackAddCouplers(unwrap(rack, QraceControlSpiRack, 'rack'), spiConfig);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackAddSpiModule(rack, address, moduleType) {
  try {
    return await addon.qraceControlSpiRackAddSpiModule(unwrap(rack, QraceControlSpiRack, 'rack'), address, moduleType);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackClearRamp(rack, module, dac) {
  try {
    return await addon.qraceControlSpiRackClearRamp(unwrap(rack, QraceControlSpiRack, 'rack'), module, dac);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackConnect(port, timeoutMs) {
  try {
    return new QraceControlSpiRack(await addon.qraceControlSpiRackConnect(port, timeoutMs));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetBatteryVoltages(rack) {
  try {
    return await addon.qraceControlSpiRackGetBatteryVoltages(unwrap(rack, QraceControlSpiRack, 'rack'));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetCouplerCurrent(rack, coupler) {
  try {
    return await addon.qraceControlSpiRackGetCouplerCurrent(unwrap(rack, QraceControlSpiRack, 'rack'), coupler);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetCurrent(rack, module, dac) {
  try {
    return await addon.qraceControlSpiRackGetCurrent(unwrap(rack, QraceControlSpiRack, 'rack'), module, dac);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetFirmwareVersion(rack) {
  try {
    return await addon.qraceControlSpiRackGetFirmwareVersion(unwrap(rack, QraceControlSpiRack, 'rack'));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetModules(rack) {
  try {
    return await addon.qraceControlSpiRackGetModules(unwrap(rack, QraceControlSpiRack, 'rack'));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetRamp(rack, module, dac) {
  try {
    return await addon.qraceControlSpiRackGetRamp(unwrap(rack, QraceControlSpiRack, 'rack'), module, dac);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetRampControl(rack) {
  try {
    return new QraceControlRampControl(await addon.qraceControlSpiRackGetRampControl(unwrap(rack, QraceControlSpiRack, 'rack')));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetSpan(rack, module, dac) {
  try {
    return await addon.qraceControlSpiRackGetSpan(unwrap(rack, QraceControlSpiRack, 'rack'), module, dac);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetStepsize(rack, module, dac) {
  try {
    return await addon.qraceControlSpiRackGetStepsize(unwrap(rack, QraceControlSpiRack, 'rack'), module, dac);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetTemperature(rack) {
  try {
    return await addon.qraceControlSpiRackGetTemperature(unwrap(rack, QraceControlSpiRack, 'rack'));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetVoltage(rack, module, dac) {
  try {
    return await addon.qraceControlSpiRackGetVoltage(unwrap(rack, QraceControlSpiRack, 'rack'), module, dac);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackSetCouplerCurrent(rack, coupler, current) {
  try {
    return await addon.qraceControlSpiRackSetCouplerCurrent(unwrap(rack, QraceControlSpiRack, 'rack'), coupler, current);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackSetCurrent(rack, module, dac, current) {
  try {
    return await addon.qraceControlSpiRackSetCurrent(unwrap(rack, QraceControlSpiRack, 'rack'), module, dac, current);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackSetDacsZero(rack) {
  try {
    return await addon.qraceControlSpiRackSetDacsZero(unwrap(rack, QraceControlSpiRack, 'rack'));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackSetRamp(rack, module, dac, rate, maxStep) {
  try {
    return await addon.qraceControlSpiRackSetRamp(unwrap(rack, QraceControlSpiRack, 'rack'), module, dac, rate, maxStep);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackSetSpan(rack, module, dac, span) {
  try {
    return await addon.qraceControlSpiRackSetSpan(unwrap(rack, QraceControlSpiRack, 'rack'), module, dac, span);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackSetVoltage(rack, module, dac, voltage) {
  try {
    return await addon.qraceControlSpiRackSetVoltage(unwrap(rack, QraceControlSpiRack, 'rack'), module, dac, voltage);
  } catch (error) {
    throw convert(error);
  }
}

function timedScheduleRead(text, format) {
  try {
    return new QraceControlTimedSchedule(addon.qraceControlTimedScheduleRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function timedScheduleToJson(schedule) {
  try {
    return addon.qraceControlTimedScheduleToJson(unwrap(schedule, QraceControlTimedSchedule, 'schedule'));
  } catch (error) {
    throw convert(error);
  }
}

module.exports = {
  version,
  QraceControlHandle,
  SPI_MAX_MODULES,
  QraceControlAcquisitionProtocol,
  QraceControlBinMode,
  QraceControlFormat,
  QraceControlGate,
  QraceControlInterpolation,
  QraceControlLoopStrategy,
  QraceControlModuleParameter,
  QraceControlOutputType,
  QraceControlOverrideKind,
  QraceControlReferencePoint,
  QraceControlSequencerStates,
  QraceControlSequencerStatuses,
  QraceControlSpan,
  QraceControlSpiModuleType,
  QraceControlStatus,
  QraceControlTimeRef,
  QraceControlTimeSource,
  QraceControlTriggerCondition,
  QraceControlTriggerOperator,
  QraceControlValuesKind,
  QraceControlAcquisitions,
  QraceControlChannels,
  QraceControlClusterInstructions,
  QraceControlCompiledInstructions,
  QraceControlConversionOptions,
  QraceControlDeviceConfig,
  QraceControlHardwareConfig,
  QraceControlNumbers,
  QraceControlOperation,
  QraceControlOutputs,
  QraceControlQbloxCluster,
  QraceControlRampControl,
  QraceControlResults,
  QraceControlRunControl,
  QraceControlSchedule,
  QraceControlScheduleBuilder,
  QraceControlSequence,
  QraceControlSequencerReport,
  QraceControlSpiRack,
  QraceControlTimedSchedule,
  acquisitionsGet,
  acquisitionsGetCount,
  channelsGet,
  clusterInstructionsRead,
  clusterInstructionsToJson,
  compile,
  compileToDevice,
  compiledInstructionsGetCluster,
  compiledInstructionsGetGeneric,
  compiledInstructionsGetGenericCount,
  compiledInstructionsGetName,
  compiledInstructionsGetNameCount,
  compiledInstructionsToJson,
  computeOutputs,
  conversionOptionsAddBools,
  conversionOptionsAddFloats,
  conversionOptionsAddInclude,
  conversionOptionsAddIntegers,
  conversionOptionsNew,
  conversionOptionsSetDevice,
  conversionOptionsSetLoopStrategy,
  conversionOptionsSetMaxOperations,
  conversionOptionsSetTimeStep,
  convertToSchedule,
  deviceConfigRead,
  deviceConfigToJson,
  getVersion,
  hardwareConfigRead,
  hardwareConfigToJson,
  numbersGet,
  operationConditional,
  operationConditionalReset,
  operationDragPulse,
  operationGate,
  operationGaussPulse,
  operationIdlePulse,
  operationIqIntegration,
  operationLoop,
  operationMarkerPulse,
  operationMeasure,
  operationNumericalPulse,
  operationRampPulse,
  operationReadClockPhase,
  operationResetClockPhase,
  operationRxy,
  operationRz,
  operationSchedule,
  operationSetClockFrequency,
  operationSetClockPhase,
  operationSetClockPhaseByReadings,
  operationShiftClockPhase,
  operationShiftClockPhaseByReadings,
  operationSoftSquarePulse,
  operationSquarePulse,
  operationStepped,
  operationStretchDelay,
  operationSynchronize,
  operationThresholdedIqIntegration,
  operationThresholdedTriggerCount,
  operationTimestamp,
  operationTimetag,
  operationTimetagTrace,
  operationTrace,
  operationTriggerCount,
  operationTriggerCountDistribution,
  operationVoltageOffset,
  outputsGet,
  outputsGetCount,
  qasmInspect,
  qasmParse,
  qbloxArm,
  qbloxArmSequencer,
  qbloxCheckErrorQueue,
  qbloxCompile,
  qbloxConnect,
  qbloxDeleteAcquisitionData,
  qbloxGetAcquisitionChannelMap,
  qbloxGetAcquisitions,
  qbloxGetChannelMap,
  qbloxGetIdentity,
  qbloxGetIoChannelConfig,
  qbloxGetIoChannelScopeData,
  qbloxGetModule,
  qbloxGetModuleCount,
  qbloxGetModuleParameter,
  qbloxGetResults,
  qbloxGetRunControl,
  qbloxGetScopeConfig,
  qbloxGetSequencerConfig,
  qbloxGetSequencerStatus,
  qbloxJoinBits,
  qbloxPrepare,
  qbloxSetAcquisitionChannelMap,
  qbloxSetChannelMap,
  qbloxSetModuleParameter,
  qbloxSetReferenceSource,
  qbloxStart,
  qbloxStartAllSequencers,
  qbloxStartSequencer,
  qbloxStopAllSequencers,
  qbloxStopSequencer,
  qbloxStoreScopeAcquisition,
  qbloxUpdateIoChannelConfig,
  qbloxUpdateScopeConfig,
  qbloxUpdateSequencerConfig,
  qbloxUploadSequence,
  qbloxWaitDone,
  qbloxWaitForSequencer,
  rampControlIsRamping,
  rampControlStop,
  resultsGet,
  resultsGetCount,
  runControlStop,
  scheduleBuilderAdd,
  scheduleBuilderBuild,
  scheduleBuilderNew,
  scheduleBuilderSetClock,
  scheduleBuilderSetDuration,
  scheduleRead,
  scheduleToJson,
  scheduleWithRepetitions,
  sequenceNew,
  sequenceRead,
  sequencerReportGet,
  spiRackAddCouplers,
  spiRackAddSpiModule,
  spiRackClearRamp,
  spiRackConnect,
  spiRackGetBatteryVoltages,
  spiRackGetCouplerCurrent,
  spiRackGetCurrent,
  spiRackGetFirmwareVersion,
  spiRackGetModules,
  spiRackGetRamp,
  spiRackGetRampControl,
  spiRackGetSpan,
  spiRackGetStepsize,
  spiRackGetTemperature,
  spiRackGetVoltage,
  spiRackSetCouplerCurrent,
  spiRackSetCurrent,
  spiRackSetDacsZero,
  spiRackSetRamp,
  spiRackSetSpan,
  spiRackSetVoltage,
  timedScheduleRead,
  timedScheduleToJson,
};
