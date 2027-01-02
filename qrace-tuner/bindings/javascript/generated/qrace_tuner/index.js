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
// Generated from the abi.json of qrace_tuner by qrace-control-bindgen. Do not edit.

'use strict';

const { join } = require('node:path');

/** The version of the library this was generated from. */
const version = '2027.1.9';

/**
 * The addon: the file the environment variable QRACE_TUNER_ADDON names, or else
 * qrace_tuner.node beside this file.
 */
function loadAddon() {
  const path = process.env.QRACE_TUNER_ADDON ?? join(__dirname, 'qrace_tuner.node');
  const loaded = { exports: {} };
  process.dlopen(loaded, path);
  return loaded.exports;
}

const addon = loadAddon();

/** What the message of a failure of the library starts with; the rest is JSON. */
const ERROR_MARK = 'qrace_tuner-error:';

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
class QraceTunerHandle {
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

const QraceControlFormat = Object.freeze({
  JSON: 0,
  YAML: 1,
  TOML: 2,
});

const QraceTunerEventKind = Object.freeze({
  STARTED: 0,
  FINISHED: 1,
});

const QraceTunerStatus = Object.freeze({
  OK: 0,
  CONNECTION_ERROR: 1,
  TIMEOUT: 2,
  PROTOCOL_ERROR: 3,
  INSTRUMENT_ERROR: 4,
  UNSUPPORTED: 5,
  INVALID_INPUT: 6,
  INTERNAL_ERROR: 7,
  STOPPED: 8,
  IO_ERROR: 9,
  ANALYSIS_FAILED: 10,
});

class QraceTunerDataset extends QraceTunerHandle {}

class QraceTunerDeviceConfig extends QraceTunerHandle {}

class QraceTunerDeviceState extends QraceTunerHandle {}

class QraceTunerFits extends QraceTunerHandle {}

class QraceTunerHardwareConfig extends QraceTunerHandle {}

class QraceTunerLimits extends QraceTunerHandle {}

class QraceTunerNodeConfig extends QraceTunerHandle {}

class QraceTunerRun extends QraceTunerHandle {}

class QraceTunerSession extends QraceTunerHandle {}

class QraceTunerSessionConfig extends QraceTunerHandle {}

class QraceTunerSpiConfig extends QraceTunerHandle {}

class QraceTunerTune extends QraceTunerHandle {}

async function analyse(node, dataset, element) {
  try {
    return new QraceTunerFits(await addon.qraceTunerAnalyse(node, unwrap(dataset, QraceTunerDataset, 'dataset'), element));
  } catch (error) {
    throw convert(error);
  }
}

function datasetGetAttributes(dataset) {
  try {
    return addon.qraceTunerDatasetGetAttributes(unwrap(dataset, QraceTunerDataset, 'dataset'));
  } catch (error) {
    throw convert(error);
  }
}

function datasetGetAxis(dataset, index) {
  try {
    return addon.qraceTunerDatasetGetAxis(unwrap(dataset, QraceTunerDataset, 'dataset'), index);
  } catch (error) {
    throw convert(error);
  }
}

function datasetGetAxisCount(dataset) {
  try {
    return addon.qraceTunerDatasetGetAxisCount(unwrap(dataset, QraceTunerDataset, 'dataset'));
  } catch (error) {
    throw convert(error);
  }
}

function datasetGetVariable(dataset, index) {
  try {
    return addon.qraceTunerDatasetGetVariable(unwrap(dataset, QraceTunerDataset, 'dataset'), index);
  } catch (error) {
    throw convert(error);
  }
}

function datasetGetVariableCount(dataset) {
  try {
    return addon.qraceTunerDatasetGetVariableCount(unwrap(dataset, QraceTunerDataset, 'dataset'));
  } catch (error) {
    throw convert(error);
  }
}

async function datasetRead(path) {
  try {
    return new QraceTunerDataset(await addon.qraceTunerDatasetRead(path));
  } catch (error) {
    throw convert(error);
  }
}

function deviceConfigRead(text, format) {
  try {
    return new QraceTunerDeviceConfig(addon.qraceTunerDeviceConfigRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function deviceConfigToJson(config) {
  try {
    return addon.qraceTunerDeviceConfigToJson(unwrap(config, QraceTunerDeviceConfig, 'config'));
  } catch (error) {
    throw convert(error);
  }
}

function deviceStateRead(text, format) {
  try {
    return new QraceTunerDeviceState(addon.qraceTunerDeviceStateRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function deviceStateToCalibrationSeed(state) {
  try {
    return addon.qraceTunerDeviceStateToCalibrationSeed(unwrap(state, QraceTunerDeviceState, 'state'));
  } catch (error) {
    throw convert(error);
  }
}

function deviceStateToJson(state) {
  try {
    return addon.qraceTunerDeviceStateToJson(unwrap(state, QraceTunerDeviceState, 'state'));
  } catch (error) {
    throw convert(error);
  }
}

function fitsGet(fits, index) {
  try {
    return addon.qraceTunerFitsGet(unwrap(fits, QraceTunerFits, 'fits'), index);
  } catch (error) {
    throw convert(error);
  }
}

function fitsGetCount(fits) {
  try {
    return addon.qraceTunerFitsGetCount(unwrap(fits, QraceTunerFits, 'fits'));
  } catch (error) {
    throw convert(error);
  }
}

async function getDeviceFile(session) {
  try {
    return await addon.qraceTunerGetDeviceFile(unwrap(session, QraceTunerSession, 'session'));
  } catch (error) {
    throw convert(error);
  }
}

async function getDeviceState(session) {
  try {
    return new QraceTunerDeviceState(await addon.qraceTunerGetDeviceState(unwrap(session, QraceTunerSession, 'session')));
  } catch (error) {
    throw convert(error);
  }
}

function hardwareConfigRead(text, format) {
  try {
    return new QraceTunerHardwareConfig(addon.qraceTunerHardwareConfigRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function hardwareConfigToJson(config) {
  try {
    return addon.qraceTunerHardwareConfigToJson(unwrap(config, QraceTunerHardwareConfig, 'config'));
  } catch (error) {
    throw convert(error);
  }
}

function limitsRead(text, format) {
  try {
    return new QraceTunerLimits(addon.qraceTunerLimitsRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function limitsToJson(limits) {
  try {
    return addon.qraceTunerLimitsToJson(unwrap(limits, QraceTunerLimits, 'limits'));
  } catch (error) {
    throw convert(error);
  }
}

function nodeConfigRead(text, format) {
  try {
    return new QraceTunerNodeConfig(addon.qraceTunerNodeConfigRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function nodeConfigToJson(config) {
  try {
    return addon.qraceTunerNodeConfigToJson(unwrap(config, QraceTunerNodeConfig, 'config'));
  } catch (error) {
    throw convert(error);
  }
}

async function open(config) {
  try {
    return new QraceTunerSession(await addon.qraceTunerOpen(unwrap(config, QraceTunerSessionConfig, 'config')));
  } catch (error) {
    throw convert(error);
  }
}

function runGet(run, index) {
  try {
    return addon.qraceTunerRunGet(unwrap(run, QraceTunerRun, 'run'), index);
  } catch (error) {
    throw convert(error);
  }
}

function runGetCount(run) {
  try {
    return addon.qraceTunerRunGetCount(unwrap(run, QraceTunerRun, 'run'));
  } catch (error) {
    throw convert(error);
  }
}

function runGetDataset(run) {
  try {
    return new QraceTunerDataset(addon.qraceTunerRunGetDataset(unwrap(run, QraceTunerRun, 'run')));
  } catch (error) {
    throw convert(error);
  }
}

function runGetFits(run, index) {
  try {
    return new QraceTunerFits(addon.qraceTunerRunGetFits(unwrap(run, QraceTunerRun, 'run'), index));
  } catch (error) {
    throw convert(error);
  }
}

function runGetNode(run) {
  try {
    return addon.qraceTunerRunGetNode(unwrap(run, QraceTunerRun, 'run'));
  } catch (error) {
    throw convert(error);
  }
}

async function runNode(session, node) {
  try {
    return new QraceTunerRun(await addon.qraceTunerRunNode(unwrap(session, QraceTunerSession, 'session'), node));
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigAddCluster(config, name, address) {
  try {
    return addon.qraceTunerSessionConfigAddCluster(unwrap(config, QraceTunerSessionConfig, 'config'), name, address);
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigAddDependency(config, node, nodes) {
  try {
    return addon.qraceTunerSessionConfigAddDependency(unwrap(config, QraceTunerSessionConfig, 'config'), node, nodes);
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigNew(qubits, deviceConfig, hardwareConfig) {
  try {
    return new QraceTunerSessionConfig(addon.qraceTunerSessionConfigNew(qubits, unwrap(deviceConfig, QraceTunerDeviceConfig, 'deviceConfig'), unwrap(hardwareConfig, QraceTunerHardwareConfig, 'hardwareConfig')));
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetCouplers(config, couplers) {
  try {
    return addon.qraceTunerSessionConfigSetCouplers(unwrap(config, QraceTunerSessionConfig, 'config'), couplers);
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetLimits(config, limits) {
  try {
    return addon.qraceTunerSessionConfigSetLimits(unwrap(config, QraceTunerSessionConfig, 'config'), unwrap(limits, QraceTunerLimits, 'limits'));
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetNodeConfig(config, nodeConfig) {
  try {
    return addon.qraceTunerSessionConfigSetNodeConfig(unwrap(config, QraceTunerSessionConfig, 'config'), unwrap(nodeConfig, QraceTunerNodeConfig, 'nodeConfig'));
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetOutput(config, output) {
  try {
    return addon.qraceTunerSessionConfigSetOutput(unwrap(config, QraceTunerSessionConfig, 'config'), output);
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetSpi(config, spiConfig, spiPort) {
  try {
    return addon.qraceTunerSessionConfigSetSpi(unwrap(config, QraceTunerSessionConfig, 'config'), unwrap(spiConfig, QraceTunerSpiConfig, 'spiConfig'), spiPort);
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetStart(config, start) {
  try {
    return addon.qraceTunerSessionConfigSetStart(unwrap(config, QraceTunerSessionConfig, 'config'), unwrap(start, QraceTunerDeviceState, 'start'));
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetTimeout(config, timeoutMs) {
  try {
    return addon.qraceTunerSessionConfigSetTimeout(unwrap(config, QraceTunerSessionConfig, 'config'), timeoutMs);
  } catch (error) {
    throw convert(error);
  }
}

function spiConfigRead(text, format) {
  try {
    return new QraceTunerSpiConfig(addon.qraceTunerSpiConfigRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function spiConfigToJson(config) {
  try {
    return addon.qraceTunerSpiConfigToJson(unwrap(config, QraceTunerSpiConfig, 'config'));
  } catch (error) {
    throw convert(error);
  }
}

async function startNodes(session, nodes) {
  try {
    return new QraceTunerTune(await addon.qraceTunerStartNodes(unwrap(session, QraceTunerSession, 'session'), nodes));
  } catch (error) {
    throw convert(error);
  }
}

async function startTune(session, target) {
  try {
    return new QraceTunerTune(await addon.qraceTunerStartTune(unwrap(session, QraceTunerSession, 'session'), target));
  } catch (error) {
    throw convert(error);
  }
}

function stop(session) {
  try {
    return addon.qraceTunerStop(unwrap(session, QraceTunerSession, 'session'));
  } catch (error) {
    throw convert(error);
  }
}

async function tuneAdvance(tune) {
  try {
    return await addon.qraceTunerTuneAdvance(unwrap(tune, QraceTunerTune, 'tune'));
  } catch (error) {
    throw convert(error);
  }
}

async function tuneEnd(tune) {
  try {
    return await addon.qraceTunerTuneEnd(unwrap(tune, QraceTunerTune, 'tune'));
  } catch (error) {
    throw convert(error);
  }
}

function tuneGetEvent(tune) {
  try {
    return addon.qraceTunerTuneGetEvent(unwrap(tune, QraceTunerTune, 'tune'));
  } catch (error) {
    throw convert(error);
  }
}

function tuneGetRun(tune) {
  try {
    return new QraceTunerRun(addon.qraceTunerTuneGetRun(unwrap(tune, QraceTunerTune, 'tune')));
  } catch (error) {
    throw convert(error);
  }
}

module.exports = {
  version,
  QraceTunerHandle,
  QraceControlFormat,
  QraceTunerEventKind,
  QraceTunerStatus,
  QraceTunerDataset,
  QraceTunerDeviceConfig,
  QraceTunerDeviceState,
  QraceTunerFits,
  QraceTunerHardwareConfig,
  QraceTunerLimits,
  QraceTunerNodeConfig,
  QraceTunerRun,
  QraceTunerSession,
  QraceTunerSessionConfig,
  QraceTunerSpiConfig,
  QraceTunerTune,
  analyse,
  datasetGetAttributes,
  datasetGetAxis,
  datasetGetAxisCount,
  datasetGetVariable,
  datasetGetVariableCount,
  datasetRead,
  deviceConfigRead,
  deviceConfigToJson,
  deviceStateRead,
  deviceStateToCalibrationSeed,
  deviceStateToJson,
  fitsGet,
  fitsGetCount,
  getDeviceFile,
  getDeviceState,
  hardwareConfigRead,
  hardwareConfigToJson,
  limitsRead,
  limitsToJson,
  nodeConfigRead,
  nodeConfigToJson,
  open,
  runGet,
  runGetCount,
  runGetDataset,
  runGetFits,
  runGetNode,
  runNode,
  sessionConfigAddCluster,
  sessionConfigAddDependency,
  sessionConfigNew,
  sessionConfigSetCouplers,
  sessionConfigSetLimits,
  sessionConfigSetNodeConfig,
  sessionConfigSetOutput,
  sessionConfigSetSpi,
  sessionConfigSetStart,
  sessionConfigSetTimeout,
  spiConfigRead,
  spiConfigToJson,
  startNodes,
  startTune,
  stop,
  tuneAdvance,
  tuneEnd,
  tuneGetEvent,
  tuneGetRun,
};
