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
// Generated from the abi.json of qrace_twin by qrace-control-bindgen. Do not edit.

'use strict';

const { join } = require('node:path');

/** The version of the library this was generated from. */
const version = '2027.1.0-rc.6';

/**
 * The addon: the file the environment variable QRACE_TWIN_ADDON names, or else
 * qrace_twin.node beside this file.
 */
function loadAddon() {
  const path = process.env.QRACE_TWIN_ADDON ?? join(__dirname, 'qrace_twin.node');
  const loaded = { exports: {} };
  process.dlopen(loaded, path);
  return loaded.exports;
}

const addon = loadAddon();

/** What the message of a failure of the library starts with; the rest is JSON. */
const ERROR_MARK = 'qrace_twin-error:';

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
class QraceTwinHandle {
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

const { TwinLibraryError: WrapperError } = require('../../dist/errors.js');

const QraceControlFormat = Object.freeze({
  JSON: 0,
  YAML: 1,
  TOML: 2,
});

const QraceTwinModuleType = Object.freeze({
  QCM: 0,
  QCM_RF: 1,
  QRM: 2,
  QRM_RF: 3,
  QTM: 4,
});

const QraceTwinPhaseDirection = Object.freeze({
  BEHIND: 0,
  AHEAD: 1,
});

const QraceTwinStatus = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  LISTEN_ERROR: 2,
  INTERNAL_ERROR: 3,
});

class QraceControlTwin extends QraceTwinHandle {}

class QraceTwinChip extends QraceTwinHandle {}

class QraceTwinWiring extends QraceTwinHandle {}

function chipGetValues(chip) {
  try {
    return addon.qraceTwinChipGetValues(unwrap(chip, QraceTwinChip, 'chip'));
  } catch (error) {
    throw convert(error);
  }
}

function chipNew(values) {
  try {
    return new QraceTwinChip(addon.qraceTwinChipNew(values));
  } catch (error) {
    throw convert(error);
  }
}

function chipRead(text, format) {
  try {
    return new QraceTwinChip(addon.qraceTwinChipRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function chipToJson(chip) {
  try {
    return addon.qraceTwinChipToJson(unwrap(chip, QraceTwinChip, 'chip'));
  } catch (error) {
    throw convert(error);
  }
}

function getAddresses(twin) {
  try {
    return addon.qraceTwinGetAddresses(unwrap(twin, QraceControlTwin, 'twin'));
  } catch (error) {
    throw convert(error);
  }
}

function getVersion() {
  try {
    return addon.qraceTwinGetVersion();
  } catch (error) {
    throw convert(error);
  }
}

async function start(chip, wiring, options) {
  try {
    return new QraceControlTwin(await addon.qraceTwinStart(unwrap(chip, QraceTwinChip, 'chip'), unwrap(wiring, QraceTwinWiring, 'wiring'), options));
  } catch (error) {
    throw convert(error);
  }
}

function wiringGetValues(wiring) {
  try {
    return addon.qraceTwinWiringGetValues(unwrap(wiring, QraceTwinWiring, 'wiring'));
  } catch (error) {
    throw convert(error);
  }
}

function wiringNew(values) {
  try {
    return new QraceTwinWiring(addon.qraceTwinWiringNew(values));
  } catch (error) {
    throw convert(error);
  }
}

function wiringRead(text, format) {
  try {
    return new QraceTwinWiring(addon.qraceTwinWiringRead(text, format));
  } catch (error) {
    throw convert(error);
  }
}

function wiringToJson(wiring) {
  try {
    return addon.qraceTwinWiringToJson(unwrap(wiring, QraceTwinWiring, 'wiring'));
  } catch (error) {
    throw convert(error);
  }
}

module.exports = {
  version,
  QraceTwinHandle,
  QraceControlFormat,
  QraceTwinModuleType,
  QraceTwinPhaseDirection,
  QraceTwinStatus,
  QraceControlTwin,
  QraceTwinChip,
  QraceTwinWiring,
  chipGetValues,
  chipNew,
  chipRead,
  chipToJson,
  getAddresses,
  getVersion,
  start,
  wiringGetValues,
  wiringNew,
  wiringRead,
  wiringToJson,
};
