// This code is part of rfqontrol-tuner.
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
// Generated from the abi.json of rfqontrol_tuner by rfqontrol-bindgen. Do not edit.

'use strict';

const { join } = require('node:path');

/** The version of the library this was generated from. */
const version = '2026.12.0';

/**
 * The addon: the file the environment variable RFQONTROL_TUNER_ADDON names, or else
 * rfqontrol_tuner.node beside this file.
 */
function loadAddon() {
  const path = process.env.RFQONTROL_TUNER_ADDON ?? join(__dirname, 'rfqontrol_tuner.node');
  const loaded = { exports: {} };
  process.dlopen(loaded, path);
  return loaded.exports;
}

const addon = loadAddon();

/** What the message of a failure of the library starts with; the rest is JSON. */
const ERROR_MARK = 'rfqontrol_tuner-error:';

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
class RfqTunerHandle {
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

const RfqFormat = Object.freeze({
  JSON: 0,
  YAML: 1,
  TOML: 2,
});

const RfqTunerEventKind = Object.freeze({
  STARTED: 0,
  FINISHED: 1,
});

const RfqTunerStatus = Object.freeze({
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

class RfqTunerDataset extends RfqTunerHandle {}

class RfqTunerDeviceConfig extends RfqTunerHandle {}

class RfqTunerDeviceState extends RfqTunerHandle {}

class RfqTunerFits extends RfqTunerHandle {}

class RfqTunerHardwareConfig extends RfqTunerHandle {}

class RfqTunerNodeConfig extends RfqTunerHandle {}

class RfqTunerRun extends RfqTunerHandle {}

class RfqTunerSession extends RfqTunerHandle {}

class RfqTunerSessionConfig extends RfqTunerHandle {}

class RfqTunerSpiConfig extends RfqTunerHandle {}

class RfqTunerTune extends RfqTunerHandle {}

async function analyse(node, dataset, element) {
  try {
    return new RfqTunerFits(await addon.rfqTunerAnalyse(node, unwrap(dataset, RfqTunerDataset, 'dataset'), element));
  } catch (error) {
    throw convert(error);
  }
}

function datasetGetAttributes(dataset) {
  try {
    return addon.rfqTunerDatasetGetAttributes(unwrap(dataset, RfqTunerDataset, 'dataset'));
  } catch (error) {
    throw convert(error);
  }
}

function datasetGetAxis(dataset, index) {
  try {
    return addon.rfqTunerDatasetGetAxis(unwrap(dataset, RfqTunerDataset, 'dataset'), index);
  } catch (error) {
    throw convert(error);
  }
}

function datasetGetAxisCount(dataset) {
  try {
    return addon.rfqTunerDatasetGetAxisCount(unwrap(dataset, RfqTunerDataset, 'dataset'));
  } catch (error) {
    throw convert(error);
  }
}

function datasetGetVariable(dataset, index) {
  try {
    return addon.rfqTunerDatasetGetVariable(unwrap(dataset, RfqTunerDataset, 'dataset'), index);
  } catch (error) {
    throw convert(error);
  }
}

function datasetGetVariableCount(dataset) {
  try {
    return addon.rfqTunerDatasetGetVariableCount(unwrap(dataset, RfqTunerDataset, 'dataset'));
  } catch (error) {
    throw convert(error);
  }
}

async function datasetRead(path) {
  try {
    return new RfqTunerDataset(await addon.rfqTunerDatasetRead(path));
  } catch (error) {
    throw convert(error);
  }
}

function deviceConfigRead(text, format) {
  try {
    return new RfqTunerDeviceConfig(addon.rfqTunerDeviceConfigRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function deviceConfigToJson(config) {
  try {
    return addon.rfqTunerDeviceConfigToJson(unwrap(config, RfqTunerDeviceConfig, 'config'));
  } catch (error) {
    throw convert(error);
  }
}

function deviceStateRead(text, format) {
  try {
    return new RfqTunerDeviceState(addon.rfqTunerDeviceStateRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function deviceStateToJson(state) {
  try {
    return addon.rfqTunerDeviceStateToJson(unwrap(state, RfqTunerDeviceState, 'state'));
  } catch (error) {
    throw convert(error);
  }
}

function fitsGet(fits, index) {
  try {
    return addon.rfqTunerFitsGet(unwrap(fits, RfqTunerFits, 'fits'), index);
  } catch (error) {
    throw convert(error);
  }
}

function fitsGetCount(fits) {
  try {
    return addon.rfqTunerFitsGetCount(unwrap(fits, RfqTunerFits, 'fits'));
  } catch (error) {
    throw convert(error);
  }
}

async function getDeviceFile(session) {
  try {
    return await addon.rfqTunerGetDeviceFile(unwrap(session, RfqTunerSession, 'session'));
  } catch (error) {
    throw convert(error);
  }
}

async function getDeviceState(session) {
  try {
    return new RfqTunerDeviceState(await addon.rfqTunerGetDeviceState(unwrap(session, RfqTunerSession, 'session')));
  } catch (error) {
    throw convert(error);
  }
}

function hardwareConfigRead(text, format) {
  try {
    return new RfqTunerHardwareConfig(addon.rfqTunerHardwareConfigRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function hardwareConfigToJson(config) {
  try {
    return addon.rfqTunerHardwareConfigToJson(unwrap(config, RfqTunerHardwareConfig, 'config'));
  } catch (error) {
    throw convert(error);
  }
}

function nodeConfigRead(text, format) {
  try {
    return new RfqTunerNodeConfig(addon.rfqTunerNodeConfigRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function nodeConfigToJson(config) {
  try {
    return addon.rfqTunerNodeConfigToJson(unwrap(config, RfqTunerNodeConfig, 'config'));
  } catch (error) {
    throw convert(error);
  }
}

async function open(config) {
  try {
    return new RfqTunerSession(await addon.rfqTunerOpen(unwrap(config, RfqTunerSessionConfig, 'config')));
  } catch (error) {
    throw convert(error);
  }
}

function runGet(run, index) {
  try {
    return addon.rfqTunerRunGet(unwrap(run, RfqTunerRun, 'run'), index);
  } catch (error) {
    throw convert(error);
  }
}

function runGetCount(run) {
  try {
    return addon.rfqTunerRunGetCount(unwrap(run, RfqTunerRun, 'run'));
  } catch (error) {
    throw convert(error);
  }
}

function runGetDataset(run) {
  try {
    return new RfqTunerDataset(addon.rfqTunerRunGetDataset(unwrap(run, RfqTunerRun, 'run')));
  } catch (error) {
    throw convert(error);
  }
}

function runGetFits(run, index) {
  try {
    return new RfqTunerFits(addon.rfqTunerRunGetFits(unwrap(run, RfqTunerRun, 'run'), index));
  } catch (error) {
    throw convert(error);
  }
}

function runGetNode(run) {
  try {
    return addon.rfqTunerRunGetNode(unwrap(run, RfqTunerRun, 'run'));
  } catch (error) {
    throw convert(error);
  }
}

async function runNode(session, node) {
  try {
    return new RfqTunerRun(await addon.rfqTunerRunNode(unwrap(session, RfqTunerSession, 'session'), node));
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigAddCluster(config, name, address) {
  try {
    return addon.rfqTunerSessionConfigAddCluster(unwrap(config, RfqTunerSessionConfig, 'config'), name, address);
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigAddDependency(config, node, nodes) {
  try {
    return addon.rfqTunerSessionConfigAddDependency(unwrap(config, RfqTunerSessionConfig, 'config'), node, nodes);
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigNew(qubits, deviceConfig, hardwareConfig) {
  try {
    return new RfqTunerSessionConfig(addon.rfqTunerSessionConfigNew(qubits, unwrap(deviceConfig, RfqTunerDeviceConfig, 'deviceConfig'), unwrap(hardwareConfig, RfqTunerHardwareConfig, 'hardwareConfig')));
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetCouplers(config, couplers) {
  try {
    return addon.rfqTunerSessionConfigSetCouplers(unwrap(config, RfqTunerSessionConfig, 'config'), couplers);
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetNodeConfig(config, nodeConfig) {
  try {
    return addon.rfqTunerSessionConfigSetNodeConfig(unwrap(config, RfqTunerSessionConfig, 'config'), unwrap(nodeConfig, RfqTunerNodeConfig, 'nodeConfig'));
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetOutput(config, output) {
  try {
    return addon.rfqTunerSessionConfigSetOutput(unwrap(config, RfqTunerSessionConfig, 'config'), output);
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetSpi(config, spiConfig, spiPort) {
  try {
    return addon.rfqTunerSessionConfigSetSpi(unwrap(config, RfqTunerSessionConfig, 'config'), unwrap(spiConfig, RfqTunerSpiConfig, 'spiConfig'), spiPort);
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetStart(config, start) {
  try {
    return addon.rfqTunerSessionConfigSetStart(unwrap(config, RfqTunerSessionConfig, 'config'), unwrap(start, RfqTunerDeviceState, 'start'));
  } catch (error) {
    throw convert(error);
  }
}

function sessionConfigSetTimeout(config, timeoutMs) {
  try {
    return addon.rfqTunerSessionConfigSetTimeout(unwrap(config, RfqTunerSessionConfig, 'config'), timeoutMs);
  } catch (error) {
    throw convert(error);
  }
}

function spiConfigRead(text, format) {
  try {
    return new RfqTunerSpiConfig(addon.rfqTunerSpiConfigRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function spiConfigToJson(config) {
  try {
    return addon.rfqTunerSpiConfigToJson(unwrap(config, RfqTunerSpiConfig, 'config'));
  } catch (error) {
    throw convert(error);
  }
}

async function startNodes(session, nodes) {
  try {
    return new RfqTunerTune(await addon.rfqTunerStartNodes(unwrap(session, RfqTunerSession, 'session'), nodes));
  } catch (error) {
    throw convert(error);
  }
}

async function startTune(session, target) {
  try {
    return new RfqTunerTune(await addon.rfqTunerStartTune(unwrap(session, RfqTunerSession, 'session'), target));
  } catch (error) {
    throw convert(error);
  }
}

function stop(session) {
  try {
    return addon.rfqTunerStop(unwrap(session, RfqTunerSession, 'session'));
  } catch (error) {
    throw convert(error);
  }
}

async function tuneAdvance(tune) {
  try {
    return await addon.rfqTunerTuneAdvance(unwrap(tune, RfqTunerTune, 'tune'));
  } catch (error) {
    throw convert(error);
  }
}

async function tuneEnd(tune) {
  try {
    return await addon.rfqTunerTuneEnd(unwrap(tune, RfqTunerTune, 'tune'));
  } catch (error) {
    throw convert(error);
  }
}

function tuneGetEvent(tune) {
  try {
    return addon.rfqTunerTuneGetEvent(unwrap(tune, RfqTunerTune, 'tune'));
  } catch (error) {
    throw convert(error);
  }
}

function tuneGetRun(tune) {
  try {
    return new RfqTunerRun(addon.rfqTunerTuneGetRun(unwrap(tune, RfqTunerTune, 'tune')));
  } catch (error) {
    throw convert(error);
  }
}

module.exports = {
  version,
  RfqTunerHandle,
  RfqFormat,
  RfqTunerEventKind,
  RfqTunerStatus,
  RfqTunerDataset,
  RfqTunerDeviceConfig,
  RfqTunerDeviceState,
  RfqTunerFits,
  RfqTunerHardwareConfig,
  RfqTunerNodeConfig,
  RfqTunerRun,
  RfqTunerSession,
  RfqTunerSessionConfig,
  RfqTunerSpiConfig,
  RfqTunerTune,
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
  deviceStateToJson,
  fitsGet,
  fitsGetCount,
  getDeviceFile,
  getDeviceState,
  hardwareConfigRead,
  hardwareConfigToJson,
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
