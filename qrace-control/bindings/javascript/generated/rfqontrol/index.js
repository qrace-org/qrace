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
//
// Generated from the abi.json of rfqontrol by rfqontrol-bindgen. Do not edit.

'use strict';

const { join } = require('node:path');

/** The version of the library this was generated from. */
const version = '2026.12.0';

/**
 * The addon: the file the environment variable RFQONTROL_ADDON names, or else
 * rfqontrol.node beside this file.
 */
function loadAddon() {
  const path = process.env.RFQONTROL_ADDON ?? join(__dirname, 'rfqontrol.node');
  const loaded = { exports: {} };
  process.dlopen(loaded, path);
  return loaded.exports;
}

const addon = loadAddon();

/** What the message of a failure of the library starts with; the rest is JSON. */
const ERROR_MARK = 'rfqontrol-error:';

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
class RfqHandle {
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

const RfqAcquisitionProtocol = Object.freeze({
  SSB_INTEGRATION_COMPLEX: 0,
  NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION: 1,
  THRESHOLDED_IQ_INTEGRATION: 2,
  TRACE: 3,
  TRIGGER_COUNT: 4,
  THRESHOLDED_TRIGGER_COUNT: 5,
  TIMETAG: 6,
  TIMETAG_TRACE: 7,
});

const RfqBinMode = Object.freeze({
  AVERAGE: 0,
  APPEND: 1,
  DISTRIBUTION: 2,
});

const RfqFormat = Object.freeze({
  JSON: 0,
  YAML: 1,
  TOML: 2,
});

const RfqGate = Object.freeze({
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

const RfqInterpolation = Object.freeze({
  LINEAR: 1,
  NEAREST: 2,
  ZERO: 3,
  SLINEAR: 4,
  QUADRATIC: 5,
  CUBIC: 6,
});

const RfqLoopStrategy = Object.freeze({
  REALTIME: 1,
  UNROLLED: 2,
});

const RfqModuleParameter = Object.freeze({
  OUTPUT_ATTENUATION: 1,
  INPUT_ATTENUATION: 2,
  INPUT_GAIN: 3,
  DAC_OFFSET: 4,
  OUTPUT_AMPLIFIER_OFFSET: 5,
  INPUT_OFFSET: 6,
  LO_FREQUENCY: 7,
  LO_ENABLED: 8,
});

const RfqOutputType = Object.freeze({
  BOOL: 0,
  INT: 1,
  UINT: 2,
  FLOAT: 3,
  ANGLE: 4,
  BIT: 5,
});

const RfqOverrideKind = Object.freeze({
  NUMBER: 1,
  TEXT: 2,
  FLAG: 3,
});

const RfqReferencePoint = Object.freeze({
  START: 1,
  CENTER: 2,
  END: 3,
});

const RfqSequencerStates = Object.freeze({
  IDLE: 0,
  ARMED: 1,
  RUNNING: 2,
  Q1_STOPPED: 3,
  STOPPED: 4,
});

const RfqSequencerStatuses = Object.freeze({
  OKAY: 0,
  WARNING: 1,
  ERROR: 2,
});

const RfqSpan = Object.freeze({
  SPAN_MAX_UNI: 0,
  SPAN_MAX_BI: 1,
  SPAN_MIN_BI: 2,
  SPAN_4V_UNI: 3,
  SPAN_4V_BI: 4,
  SPAN_8V_UNI: 5,
  SPAN_8V_BI: 6,
  SPAN_2V_BI: 7,
});

const RfqSpiModuleType = Object.freeze({
  S4G: 0,
  D5A: 1,
});

const RfqStatus = Object.freeze({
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

const RfqTimeRef = Object.freeze({
  START: 1,
  END: 2,
  FIRST: 3,
  TIMESTAMP: 4,
  PORT: 5,
});

const RfqTimeSource = Object.freeze({
  FIRST: 1,
  SECOND: 2,
  LAST: 3,
});

const RfqTriggerCondition = Object.freeze({
  LESS_THAN: 1,
  GREATER_THAN_EQUAL_TO: 2,
});

const RfqTriggerOperator = Object.freeze({
  OR: 1,
  NOR: 2,
  AND: 3,
  NAND: 4,
  XOR: 5,
  XNOR: 6,
});

const RfqValuesKind = Object.freeze({
  IQ: 0,
  THRESHOLDED: 1,
  COUNTS: 2,
  DISTRIBUTION: 3,
  TIMES: 4,
  TIME_TRACES: 5,
});

class RfqAcquisitions extends RfqHandle {}

class RfqChannels extends RfqHandle {}

class RfqClusterInstructions extends RfqHandle {}

class RfqCompiledInstructions extends RfqHandle {}

class RfqConversionOptions extends RfqHandle {}

class RfqDeviceConfig extends RfqHandle {}

class RfqHardwareConfig extends RfqHandle {}

class RfqNumbers extends RfqHandle {}

class RfqOperation extends RfqHandle {}

class RfqOutputs extends RfqHandle {}

class RfqQbloxCluster extends RfqHandle {}

class RfqRampControl extends RfqHandle {}

class RfqResults extends RfqHandle {}

class RfqSchedule extends RfqHandle {}

class RfqScheduleBuilder extends RfqHandle {}

class RfqSequence extends RfqHandle {}

class RfqSequencerReport extends RfqHandle {}

class RfqSpiRack extends RfqHandle {}

class RfqTimedSchedule extends RfqHandle {}

function acquisitionsGet(acquisitions, index) {
  try {
    return addon.rfqAcquisitionsGet(unwrap(acquisitions, RfqAcquisitions, 'acquisitions'), index);
  } catch (error) {
    throw convert(error);
  }
}

function acquisitionsGetCount(acquisitions) {
  try {
    return addon.rfqAcquisitionsGetCount(unwrap(acquisitions, RfqAcquisitions, 'acquisitions'));
  } catch (error) {
    throw convert(error);
  }
}

function channelsGet(channels) {
  try {
    return addon.rfqChannelsGet(unwrap(channels, RfqChannels, 'channels'));
  } catch (error) {
    throw convert(error);
  }
}

function clusterInstructionsRead(text, format) {
  try {
    return new RfqClusterInstructions(addon.rfqClusterInstructionsRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function clusterInstructionsToJson(instructions) {
  try {
    return addon.rfqClusterInstructionsToJson(unwrap(instructions, RfqClusterInstructions, 'instructions'));
  } catch (error) {
    throw convert(error);
  }
}

async function compile(qasm, device, hardware, repetitions, options) {
  try {
    return new RfqCompiledInstructions(await addon.rfqCompile(qasm, unwrap(device, RfqDeviceConfig, 'device'), unwrap(hardware, RfqHardwareConfig, 'hardware'), repetitions, unwrap(options, RfqConversionOptions, 'options')));
  } catch (error) {
    throw convert(error);
  }
}

async function compileToDevice(schedule, device) {
  try {
    return new RfqTimedSchedule(await addon.rfqCompileToDevice(unwrap(schedule, RfqSchedule, 'schedule'), unwrap(device, RfqDeviceConfig, 'device')));
  } catch (error) {
    throw convert(error);
  }
}

function compiledInstructionsGetCluster(compiled, name) {
  try {
    return new RfqClusterInstructions(addon.rfqCompiledInstructionsGetCluster(unwrap(compiled, RfqCompiledInstructions, 'compiled'), name));
  } catch (error) {
    throw convert(error);
  }
}

function compiledInstructionsGetGeneric(compiled, index) {
  try {
    return addon.rfqCompiledInstructionsGetGeneric(unwrap(compiled, RfqCompiledInstructions, 'compiled'), index);
  } catch (error) {
    throw convert(error);
  }
}

function compiledInstructionsGetGenericCount(compiled) {
  try {
    return addon.rfqCompiledInstructionsGetGenericCount(unwrap(compiled, RfqCompiledInstructions, 'compiled'));
  } catch (error) {
    throw convert(error);
  }
}

function compiledInstructionsGetName(compiled, index) {
  try {
    return addon.rfqCompiledInstructionsGetName(unwrap(compiled, RfqCompiledInstructions, 'compiled'), index);
  } catch (error) {
    throw convert(error);
  }
}

function compiledInstructionsGetNameCount(compiled) {
  try {
    return addon.rfqCompiledInstructionsGetNameCount(unwrap(compiled, RfqCompiledInstructions, 'compiled'));
  } catch (error) {
    throw convert(error);
  }
}

function compiledInstructionsToJson(compiled) {
  try {
    return addon.rfqCompiledInstructionsToJson(unwrap(compiled, RfqCompiledInstructions, 'compiled'));
  } catch (error) {
    throw convert(error);
  }
}

async function computeOutputs(qasm, options, results, repetitions) {
  try {
    return new RfqOutputs(await addon.rfqComputeOutputs(qasm, unwrap(options, RfqConversionOptions, 'options'), results, repetitions));
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsAddBools(options, name, values, dimensions) {
  try {
    return addon.rfqConversionOptionsAddBools(unwrap(options, RfqConversionOptions, 'options'), name, values, dimensions);
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsAddFloats(options, name, values, dimensions) {
  try {
    return addon.rfqConversionOptionsAddFloats(unwrap(options, RfqConversionOptions, 'options'), name, values, dimensions);
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsAddInclude(options, name, text) {
  try {
    return addon.rfqConversionOptionsAddInclude(unwrap(options, RfqConversionOptions, 'options'), name, text);
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsAddIntegers(options, name, values, dimensions) {
  try {
    return addon.rfqConversionOptionsAddIntegers(unwrap(options, RfqConversionOptions, 'options'), name, values, dimensions);
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsNew() {
  try {
    return new RfqConversionOptions(addon.rfqConversionOptionsNew());
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsSetDevice(options, device) {
  try {
    return addon.rfqConversionOptionsSetDevice(unwrap(options, RfqConversionOptions, 'options'), unwrap(device, RfqDeviceConfig, 'device'));
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsSetLoopStrategy(options, strategy) {
  try {
    return addon.rfqConversionOptionsSetLoopStrategy(unwrap(options, RfqConversionOptions, 'options'), strategy);
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsSetMaxOperations(options, maxOperations) {
  try {
    return addon.rfqConversionOptionsSetMaxOperations(unwrap(options, RfqConversionOptions, 'options'), maxOperations);
  } catch (error) {
    throw convert(error);
  }
}

function conversionOptionsSetTimeStep(options, timeStep) {
  try {
    return addon.rfqConversionOptionsSetTimeStep(unwrap(options, RfqConversionOptions, 'options'), timeStep);
  } catch (error) {
    throw convert(error);
  }
}

async function convertToSchedule(qasm, options) {
  try {
    return new RfqSchedule(await addon.rfqConvertToSchedule(qasm, unwrap(options, RfqConversionOptions, 'options')));
  } catch (error) {
    throw convert(error);
  }
}

function deviceConfigRead(text, format) {
  try {
    return new RfqDeviceConfig(addon.rfqDeviceConfigRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function deviceConfigToJson(config) {
  try {
    return addon.rfqDeviceConfigToJson(unwrap(config, RfqDeviceConfig, 'config'));
  } catch (error) {
    throw convert(error);
  }
}

function getVersion() {
  try {
    return addon.rfqGetVersion();
  } catch (error) {
    throw convert(error);
  }
}

function hardwareConfigRead(text, format) {
  try {
    return new RfqHardwareConfig(addon.rfqHardwareConfigRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function hardwareConfigToJson(config) {
  try {
    return addon.rfqHardwareConfigToJson(unwrap(config, RfqHardwareConfig, 'config'));
  } catch (error) {
    throw convert(error);
  }
}

function numbersGet(numbers) {
  try {
    return addon.rfqNumbersGet(unwrap(numbers, RfqNumbers, 'numbers'));
  } catch (error) {
    throw convert(error);
  }
}

function operationConditional(body, labels, operator) {
  try {
    return new RfqOperation(addon.rfqOperationConditional(unwrap(body, RfqOperation, 'body'), labels, operator));
  } catch (error) {
    throw convert(error);
  }
}

function operationConditionalReset(qubit, acqLabel, averageSegmentRepetitions) {
  try {
    return new RfqOperation(addon.rfqOperationConditionalReset(qubit, acqLabel, averageSegmentRepetitions));
  } catch (error) {
    throw convert(error);
  }
}

function operationDragPulse(amplitude, beta, duration, port, clock, sigma, phase) {
  try {
    return new RfqOperation(addon.rfqOperationDragPulse(amplitude, beta, duration, port, clock, sigma, phase));
  } catch (error) {
    throw convert(error);
  }
}

function operationGate(gate, qubits, overrides) {
  try {
    return new RfqOperation(addon.rfqOperationGate(gate, qubits, overrides));
  } catch (error) {
    throw convert(error);
  }
}

function operationGaussPulse(amplitude, duration, port, clock, sigma, phase) {
  try {
    return new RfqOperation(addon.rfqOperationGaussPulse(amplitude, duration, port, clock, sigma, phase));
  } catch (error) {
    throw convert(error);
  }
}

function operationIdlePulse(duration) {
  try {
    return new RfqOperation(addon.rfqOperationIdlePulse(duration));
  } catch (error) {
    throw convert(error);
  }
}

function operationIqIntegration(port, clock, duration, acqLabel, weightsA, weightsB, averageSegmentRepetitions) {
  try {
    return new RfqOperation(addon.rfqOperationIqIntegration(port, clock, duration, acqLabel, weightsA, weightsB, averageSegmentRepetitions));
  } catch (error) {
    throw convert(error);
  }
}

function operationLoop(body, repetitions, strategy) {
  try {
    return new RfqOperation(addon.rfqOperationLoop(unwrap(body, RfqOperation, 'body'), repetitions, strategy));
  } catch (error) {
    throw convert(error);
  }
}

function operationMarkerPulse(duration, port, clock, fineStartDelay, fineEndDelay) {
  try {
    return new RfqOperation(addon.rfqOperationMarkerPulse(duration, port, clock, fineStartDelay, fineEndDelay));
  } catch (error) {
    throw convert(error);
  }
}

function operationMeasure(qubits, acqLabel, acqProtocol, averageSegmentRepetitions, feedbackTriggerLabel, overrides) {
  try {
    return new RfqOperation(addon.rfqOperationMeasure(qubits, acqLabel, acqProtocol, averageSegmentRepetitions, feedbackTriggerLabel, overrides));
  } catch (error) {
    throw convert(error);
  }
}

function operationNumericalPulse(samples, tSamples, port, clock, amplitude, interpolation, phase) {
  try {
    return new RfqOperation(addon.rfqOperationNumericalPulse(samples, tSamples, port, clock, amplitude, interpolation, phase));
  } catch (error) {
    throw convert(error);
  }
}

function operationRampPulse(amplitude, duration, port, clock, phase) {
  try {
    return new RfqOperation(addon.rfqOperationRampPulse(amplitude, duration, port, clock, phase));
  } catch (error) {
    throw convert(error);
  }
}

function operationReadClockPhase(clock, reading) {
  try {
    return new RfqOperation(addon.rfqOperationReadClockPhase(clock, reading));
  } catch (error) {
    throw convert(error);
  }
}

function operationResetClockPhase(clock) {
  try {
    return new RfqOperation(addon.rfqOperationResetClockPhase(clock));
  } catch (error) {
    throw convert(error);
  }
}

function operationRxy(theta, phi, qubit, overrides) {
  try {
    return new RfqOperation(addon.rfqOperationRxy(theta, phi, qubit, overrides));
  } catch (error) {
    throw convert(error);
  }
}

function operationRz(theta, qubit, overrides) {
  try {
    return new RfqOperation(addon.rfqOperationRz(theta, qubit, overrides));
  } catch (error) {
    throw convert(error);
  }
}

function operationSchedule(schedule) {
  try {
    return new RfqOperation(addon.rfqOperationSchedule(unwrap(schedule, RfqSchedule, 'schedule')));
  } catch (error) {
    throw convert(error);
  }
}

function operationSetClockFrequency(clock, frequency) {
  try {
    return new RfqOperation(addon.rfqOperationSetClockFrequency(clock, frequency));
  } catch (error) {
    throw convert(error);
  }
}

function operationSetClockPhase(phase, clock) {
  try {
    return new RfqOperation(addon.rfqOperationSetClockPhase(phase, clock));
  } catch (error) {
    throw convert(error);
  }
}

function operationSetClockPhaseByReadings(phase, clock, names, factors) {
  try {
    return new RfqOperation(addon.rfqOperationSetClockPhaseByReadings(phase, clock, names, factors));
  } catch (error) {
    throw convert(error);
  }
}

function operationShiftClockPhase(phaseShift, clock) {
  try {
    return new RfqOperation(addon.rfqOperationShiftClockPhase(phaseShift, clock));
  } catch (error) {
    throw convert(error);
  }
}

function operationShiftClockPhaseByReadings(phaseShift, clock, names, factors) {
  try {
    return new RfqOperation(addon.rfqOperationShiftClockPhaseByReadings(phaseShift, clock, names, factors));
  } catch (error) {
    throw convert(error);
  }
}

function operationSoftSquarePulse(amplitude, duration, port, clock, phase) {
  try {
    return new RfqOperation(addon.rfqOperationSoftSquarePulse(amplitude, duration, port, clock, phase));
  } catch (error) {
    throw convert(error);
  }
}

function operationSquarePulse(amplitude, duration, port, clock, phase) {
  try {
    return new RfqOperation(addon.rfqOperationSquarePulse(amplitude, duration, port, clock, phase));
  } catch (error) {
    throw convert(error);
  }
}

function operationStepped(operation, step) {
  try {
    return new RfqOperation(addon.rfqOperationStepped(unwrap(operation, RfqOperation, 'operation'), step));
  } catch (error) {
    throw convert(error);
  }
}

function operationStretchDelay(duration, names, factors) {
  try {
    return new RfqOperation(addon.rfqOperationStretchDelay(duration, names, factors));
  } catch (error) {
    throw convert(error);
  }
}

function operationSynchronize() {
  try {
    return new RfqOperation(addon.rfqOperationSynchronize());
  } catch (error) {
    throw convert(error);
  }
}

function operationThresholdedIqIntegration(port, clock, duration, acqLabel, acqRotation, acqThreshold, averageSegmentRepetitions, feedbackTriggerLabel) {
  try {
    return new RfqOperation(addon.rfqOperationThresholdedIqIntegration(port, clock, duration, acqLabel, acqRotation, acqThreshold, averageSegmentRepetitions, feedbackTriggerLabel));
  } catch (error) {
    throw convert(error);
  }
}

function operationThresholdedTriggerCount(port, clock, duration, threshold, feedbackTriggerCondition, acqLabel, averageSegmentRepetitions, feedbackTriggerLabel) {
  try {
    return new RfqOperation(addon.rfqOperationThresholdedTriggerCount(port, clock, duration, threshold, feedbackTriggerCondition, acqLabel, averageSegmentRepetitions, feedbackTriggerLabel));
  } catch (error) {
    throw convert(error);
  }
}

function operationTimestamp(port, clock) {
  try {
    return new RfqOperation(addon.rfqOperationTimestamp(port, clock));
  } catch (error) {
    throw convert(error);
  }
}

function operationTimetag(duration, port, clock, acqLabel, averageSegmentRepetitions, timeSource, timeRef, timeRefPort, fineStartDelay, fineEndDelay) {
  try {
    return new RfqOperation(addon.rfqOperationTimetag(duration, port, clock, acqLabel, averageSegmentRepetitions, timeSource, timeRef, timeRefPort, fineStartDelay, fineEndDelay));
  } catch (error) {
    throw convert(error);
  }
}

function operationTimetagTrace(duration, port, clock, acqLabel, timeRef, timeRefPort, fineStartDelay, fineEndDelay) {
  try {
    return new RfqOperation(addon.rfqOperationTimetagTrace(duration, port, clock, acqLabel, timeRef, timeRefPort, fineStartDelay, fineEndDelay));
  } catch (error) {
    throw convert(error);
  }
}

function operationTrace(duration, port, clock, acqLabel) {
  try {
    return new RfqOperation(addon.rfqOperationTrace(duration, port, clock, acqLabel));
  } catch (error) {
    throw convert(error);
  }
}

function operationTriggerCount(port, clock, duration, acqLabel, averageSegmentRepetitions, fineStartDelay, fineEndDelay) {
  try {
    return new RfqOperation(addon.rfqOperationTriggerCount(port, clock, duration, acqLabel, averageSegmentRepetitions, fineStartDelay, fineEndDelay));
  } catch (error) {
    throw convert(error);
  }
}

function operationTriggerCountDistribution(port, clock, duration, acqLabel, fineStartDelay, fineEndDelay) {
  try {
    return new RfqOperation(addon.rfqOperationTriggerCountDistribution(port, clock, duration, acqLabel, fineStartDelay, fineEndDelay));
  } catch (error) {
    throw convert(error);
  }
}

function operationVoltageOffset(offsetPathI, offsetPathQ, port, clock) {
  try {
    return new RfqOperation(addon.rfqOperationVoltageOffset(offsetPathI, offsetPathQ, port, clock));
  } catch (error) {
    throw convert(error);
  }
}

function outputsGet(outputs, index) {
  try {
    return addon.rfqOutputsGet(unwrap(outputs, RfqOutputs, 'outputs'), index);
  } catch (error) {
    throw convert(error);
  }
}

function outputsGetCount(outputs) {
  try {
    return addon.rfqOutputsGetCount(unwrap(outputs, RfqOutputs, 'outputs'));
  } catch (error) {
    throw convert(error);
  }
}

async function qasmInspect(qasm, options) {
  try {
    return await addon.rfqQasmInspect(qasm, unwrap(options, RfqConversionOptions, 'options'));
  } catch (error) {
    throw convert(error);
  }
}

async function qasmParse(qasm) {
  try {
    return await addon.rfqQasmParse(qasm);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxArm(cluster, instructions) {
  try {
    return await addon.rfqQbloxArm(unwrap(cluster, RfqQbloxCluster, 'cluster'), unwrap(instructions, RfqClusterInstructions, 'instructions'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxArmSequencer(cluster, slot, sequencer) {
  try {
    return await addon.rfqQbloxArmSequencer(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxCheckErrorQueue(cluster) {
  try {
    return await addon.rfqQbloxCheckErrorQueue(unwrap(cluster, RfqQbloxCluster, 'cluster'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxCompile(schedule, hardware) {
  try {
    return new RfqCompiledInstructions(await addon.rfqQbloxCompile(unwrap(schedule, RfqTimedSchedule, 'schedule'), unwrap(hardware, RfqHardwareConfig, 'hardware')));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxConnect(address, timeoutMs) {
  try {
    return new RfqQbloxCluster(await addon.rfqQbloxConnect(address, timeoutMs));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxDeleteAcquisitionData(cluster, slot, sequencer) {
  try {
    return await addon.rfqQbloxDeleteAcquisitionData(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetAcquisitionChannelMap(cluster, slot, sequencer) {
  try {
    return new RfqChannels(await addon.rfqQbloxGetAcquisitionChannelMap(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetAcquisitions(cluster, slot, sequencer) {
  try {
    return new RfqAcquisitions(await addon.rfqQbloxGetAcquisitions(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetChannelMap(cluster, slot, sequencer) {
  try {
    return new RfqChannels(await addon.rfqQbloxGetChannelMap(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetIdentity(cluster) {
  try {
    return await addon.rfqQbloxGetIdentity(unwrap(cluster, RfqQbloxCluster, 'cluster'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetIoChannelConfig(cluster, slot, channel) {
  try {
    return await addon.rfqQbloxGetIoChannelConfig(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, channel);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetIoChannelScopeData(cluster, slot, channel) {
  try {
    return await addon.rfqQbloxGetIoChannelScopeData(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, channel);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetModule(cluster, index) {
  try {
    return await addon.rfqQbloxGetModule(unwrap(cluster, RfqQbloxCluster, 'cluster'), index);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetModuleCount(cluster) {
  try {
    return await addon.rfqQbloxGetModuleCount(unwrap(cluster, RfqQbloxCluster, 'cluster'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetModuleParameter(cluster, slot, parameter, index) {
  try {
    return await addon.rfqQbloxGetModuleParameter(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, parameter, index);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetResults(cluster, instructions) {
  try {
    return new RfqResults(await addon.rfqQbloxGetResults(unwrap(cluster, RfqQbloxCluster, 'cluster'), unwrap(instructions, RfqClusterInstructions, 'instructions')));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetScopeConfig(cluster, slot) {
  try {
    return await addon.rfqQbloxGetScopeConfig(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetSequencerConfig(cluster, slot, sequencer) {
  try {
    return await addon.rfqQbloxGetSequencerConfig(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxGetSequencerStatus(cluster, slot, sequencer) {
  try {
    return new RfqSequencerReport(await addon.rfqQbloxGetSequencerStatus(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxJoinBits(results, register) {
  try {
    return new RfqNumbers(await addon.rfqQbloxJoinBits(results, register));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxPrepare(cluster, instructions) {
  try {
    return await addon.rfqQbloxPrepare(unwrap(cluster, RfqQbloxCluster, 'cluster'), unwrap(instructions, RfqClusterInstructions, 'instructions'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxSetAcquisitionChannelMap(cluster, slot, sequencer, map) {
  try {
    return await addon.rfqQbloxSetAcquisitionChannelMap(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer, map);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxSetChannelMap(cluster, slot, sequencer, map) {
  try {
    return await addon.rfqQbloxSetChannelMap(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer, map);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxSetModuleParameter(cluster, slot, parameter, index, value) {
  try {
    return await addon.rfqQbloxSetModuleParameter(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, parameter, index, value);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxSetReferenceSource(cluster, isInternal) {
  try {
    return await addon.rfqQbloxSetReferenceSource(unwrap(cluster, RfqQbloxCluster, 'cluster'), isInternal);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxStart(cluster, instructions) {
  try {
    return await addon.rfqQbloxStart(unwrap(cluster, RfqQbloxCluster, 'cluster'), unwrap(instructions, RfqClusterInstructions, 'instructions'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxStartAllSequencers(cluster) {
  try {
    return await addon.rfqQbloxStartAllSequencers(unwrap(cluster, RfqQbloxCluster, 'cluster'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxStartSequencer(cluster, slot, sequencer) {
  try {
    return await addon.rfqQbloxStartSequencer(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxStopAllSequencers(cluster) {
  try {
    return await addon.rfqQbloxStopAllSequencers(unwrap(cluster, RfqQbloxCluster, 'cluster'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxStopSequencer(cluster, slot, sequencer) {
  try {
    return await addon.rfqQbloxStopSequencer(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxStoreScopeAcquisition(cluster, slot, sequencer, name) {
  try {
    return await addon.rfqQbloxStoreScopeAcquisition(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer, name);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxUpdateIoChannelConfig(cluster, slot, channel, changesJson) {
  try {
    return await addon.rfqQbloxUpdateIoChannelConfig(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, channel, changesJson);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxUpdateScopeConfig(cluster, slot, changesJson) {
  try {
    return await addon.rfqQbloxUpdateScopeConfig(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, changesJson);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxUpdateSequencerConfig(cluster, slot, sequencer, changesJson) {
  try {
    return await addon.rfqQbloxUpdateSequencerConfig(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer, changesJson);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxUploadSequence(cluster, slot, sequencer, sequence) {
  try {
    return await addon.rfqQbloxUploadSequence(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer, unwrap(sequence, RfqSequence, 'sequence'));
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxWaitDone(cluster, instructions, timeoutMs) {
  try {
    return await addon.rfqQbloxWaitDone(unwrap(cluster, RfqQbloxCluster, 'cluster'), unwrap(instructions, RfqClusterInstructions, 'instructions'), timeoutMs);
  } catch (error) {
    throw convert(error);
  }
}

async function qbloxWaitForSequencer(cluster, slot, sequencer, timeoutMs) {
  try {
    return new RfqSequencerReport(await addon.rfqQbloxWaitForSequencer(unwrap(cluster, RfqQbloxCluster, 'cluster'), slot, sequencer, timeoutMs));
  } catch (error) {
    throw convert(error);
  }
}

function rampControlIsRamping(control) {
  try {
    return addon.rfqRampControlIsRamping(unwrap(control, RfqRampControl, 'control'));
  } catch (error) {
    throw convert(error);
  }
}

function rampControlStop(control) {
  try {
    return addon.rfqRampControlStop(unwrap(control, RfqRampControl, 'control'));
  } catch (error) {
    throw convert(error);
  }
}

function resultsGet(results, index) {
  try {
    return addon.rfqResultsGet(unwrap(results, RfqResults, 'results'), index);
  } catch (error) {
    throw convert(error);
  }
}

function resultsGetCount(results) {
  try {
    return addon.rfqResultsGetCount(unwrap(results, RfqResults, 'results'));
  } catch (error) {
    throw convert(error);
  }
}

function scheduleBuilderAdd(builder, operation, placement, constraints) {
  try {
    return addon.rfqScheduleBuilderAdd(unwrap(builder, RfqScheduleBuilder, 'builder'), unwrap(operation, RfqOperation, 'operation'), placement, constraints);
  } catch (error) {
    throw convert(error);
  }
}

function scheduleBuilderBuild(builder) {
  try {
    return new RfqSchedule(addon.rfqScheduleBuilderBuild(unwrap(builder, RfqScheduleBuilder, 'builder')));
  } catch (error) {
    throw convert(error);
  }
}

function scheduleBuilderNew(name, repetitions) {
  try {
    return new RfqScheduleBuilder(addon.rfqScheduleBuilderNew(name, repetitions));
  } catch (error) {
    throw convert(error);
  }
}

function scheduleBuilderSetClock(builder, clock, frequency) {
  try {
    return addon.rfqScheduleBuilderSetClock(unwrap(builder, RfqScheduleBuilder, 'builder'), clock, frequency);
  } catch (error) {
    throw convert(error);
  }
}

function scheduleBuilderSetDuration(builder, duration) {
  try {
    return addon.rfqScheduleBuilderSetDuration(unwrap(builder, RfqScheduleBuilder, 'builder'), duration);
  } catch (error) {
    throw convert(error);
  }
}

function scheduleRead(text, format) {
  try {
    return new RfqSchedule(addon.rfqScheduleRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function scheduleToJson(schedule) {
  try {
    return addon.rfqScheduleToJson(unwrap(schedule, RfqSchedule, 'schedule'));
  } catch (error) {
    throw convert(error);
  }
}

function scheduleWithRepetitions(schedule, repetitions) {
  try {
    return new RfqSchedule(addon.rfqScheduleWithRepetitions(unwrap(schedule, RfqSchedule, 'schedule'), repetitions));
  } catch (error) {
    throw convert(error);
  }
}

function sequenceNew(program, waveforms, weights, acquisitions) {
  try {
    return new RfqSequence(addon.rfqSequenceNew(program, waveforms, weights, acquisitions));
  } catch (error) {
    throw convert(error);
  }
}

function sequenceRead(text, format) {
  try {
    return new RfqSequence(addon.rfqSequenceRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function sequencerReportGet(report) {
  try {
    return addon.rfqSequencerReportGet(unwrap(report, RfqSequencerReport, 'report'));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackAddSpiModule(rack, address, moduleType) {
  try {
    return await addon.rfqSpiRackAddSpiModule(unwrap(rack, RfqSpiRack, 'rack'), address, moduleType);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackClearRamp(rack, module, dac) {
  try {
    return await addon.rfqSpiRackClearRamp(unwrap(rack, RfqSpiRack, 'rack'), module, dac);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackConnect(port, timeoutMs) {
  try {
    return new RfqSpiRack(await addon.rfqSpiRackConnect(port, timeoutMs));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetBatteryVoltages(rack) {
  try {
    return await addon.rfqSpiRackGetBatteryVoltages(unwrap(rack, RfqSpiRack, 'rack'));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetCurrent(rack, module, dac) {
  try {
    return await addon.rfqSpiRackGetCurrent(unwrap(rack, RfqSpiRack, 'rack'), module, dac);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetFirmwareVersion(rack) {
  try {
    return await addon.rfqSpiRackGetFirmwareVersion(unwrap(rack, RfqSpiRack, 'rack'));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetModules(rack) {
  try {
    return await addon.rfqSpiRackGetModules(unwrap(rack, RfqSpiRack, 'rack'));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetRamp(rack, module, dac) {
  try {
    return await addon.rfqSpiRackGetRamp(unwrap(rack, RfqSpiRack, 'rack'), module, dac);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetRampControl(rack) {
  try {
    return new RfqRampControl(await addon.rfqSpiRackGetRampControl(unwrap(rack, RfqSpiRack, 'rack')));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetSpan(rack, module, dac) {
  try {
    return await addon.rfqSpiRackGetSpan(unwrap(rack, RfqSpiRack, 'rack'), module, dac);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetStepsize(rack, module, dac) {
  try {
    return await addon.rfqSpiRackGetStepsize(unwrap(rack, RfqSpiRack, 'rack'), module, dac);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetTemperature(rack) {
  try {
    return await addon.rfqSpiRackGetTemperature(unwrap(rack, RfqSpiRack, 'rack'));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackGetVoltage(rack, module, dac) {
  try {
    return await addon.rfqSpiRackGetVoltage(unwrap(rack, RfqSpiRack, 'rack'), module, dac);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackSetCurrent(rack, module, dac, current) {
  try {
    return await addon.rfqSpiRackSetCurrent(unwrap(rack, RfqSpiRack, 'rack'), module, dac, current);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackSetDacsZero(rack) {
  try {
    return await addon.rfqSpiRackSetDacsZero(unwrap(rack, RfqSpiRack, 'rack'));
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackSetRamp(rack, module, dac, rate, maxStep) {
  try {
    return await addon.rfqSpiRackSetRamp(unwrap(rack, RfqSpiRack, 'rack'), module, dac, rate, maxStep);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackSetSpan(rack, module, dac, span) {
  try {
    return await addon.rfqSpiRackSetSpan(unwrap(rack, RfqSpiRack, 'rack'), module, dac, span);
  } catch (error) {
    throw convert(error);
  }
}

async function spiRackSetVoltage(rack, module, dac, voltage) {
  try {
    return await addon.rfqSpiRackSetVoltage(unwrap(rack, RfqSpiRack, 'rack'), module, dac, voltage);
  } catch (error) {
    throw convert(error);
  }
}

function timedScheduleRead(text, format) {
  try {
    return new RfqTimedSchedule(addon.rfqTimedScheduleRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function timedScheduleToJson(schedule) {
  try {
    return addon.rfqTimedScheduleToJson(unwrap(schedule, RfqTimedSchedule, 'schedule'));
  } catch (error) {
    throw convert(error);
  }
}

module.exports = {
  version,
  RfqHandle,
  SPI_MAX_MODULES,
  RfqAcquisitionProtocol,
  RfqBinMode,
  RfqFormat,
  RfqGate,
  RfqInterpolation,
  RfqLoopStrategy,
  RfqModuleParameter,
  RfqOutputType,
  RfqOverrideKind,
  RfqReferencePoint,
  RfqSequencerStates,
  RfqSequencerStatuses,
  RfqSpan,
  RfqSpiModuleType,
  RfqStatus,
  RfqTimeRef,
  RfqTimeSource,
  RfqTriggerCondition,
  RfqTriggerOperator,
  RfqValuesKind,
  RfqAcquisitions,
  RfqChannels,
  RfqClusterInstructions,
  RfqCompiledInstructions,
  RfqConversionOptions,
  RfqDeviceConfig,
  RfqHardwareConfig,
  RfqNumbers,
  RfqOperation,
  RfqOutputs,
  RfqQbloxCluster,
  RfqRampControl,
  RfqResults,
  RfqSchedule,
  RfqScheduleBuilder,
  RfqSequence,
  RfqSequencerReport,
  RfqSpiRack,
  RfqTimedSchedule,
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
  spiRackAddSpiModule,
  spiRackClearRamp,
  spiRackConnect,
  spiRackGetBatteryVoltages,
  spiRackGetCurrent,
  spiRackGetFirmwareVersion,
  spiRackGetModules,
  spiRackGetRamp,
  spiRackGetRampControl,
  spiRackGetSpan,
  spiRackGetStepsize,
  spiRackGetTemperature,
  spiRackGetVoltage,
  spiRackSetCurrent,
  spiRackSetDacsZero,
  spiRackSetRamp,
  spiRackSetSpan,
  spiRackSetVoltage,
  timedScheduleRead,
  timedScheduleToJson,
};
