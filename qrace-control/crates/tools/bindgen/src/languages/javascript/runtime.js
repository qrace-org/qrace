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

'use strict';

const { join } = require('node:path');

/** The version of the library this was generated from. */
const version = '__VERSION__';

/**
 * The addon: the file the environment variable __ADDON_VARIABLE__ names, or else
 * __ADDON_FILE__ beside this file.
 */
function loadAddon() {
  const path = process.env.__ADDON_VARIABLE__ ?? join(__dirname, '__ADDON_FILE__');
  const loaded = { exports: {} };
  process.dlopen(loaded, path);
  return loaded.exports;
}

const addon = loadAddon();

/** What the message of a failure of the library starts with; the rest is JSON. */
const ERROR_MARK = '__NAME__-error:';

/** Where a handle keeps what the addon gave for it. */
const NATIVE = Symbol('native');

/** A call the library refused or failed. */
class __PREFIX__Error extends Error {
  constructor(fields) {
    super(fields.message);
    this.name = '__PREFIX__Error';
    this.kind = fields.kind;
    this.line = fields.line;
    this.column = fields.column;
    this.detail = fields.detail;
  }
}

/** The error to throw for one the addon threw: the library's own, if it is one. */
function convert(error) {
  if (error instanceof Error && error.message.startsWith(ERROR_MARK)) {
    return new __PREFIX__Error(JSON.parse(error.message.slice(ERROR_MARK.length)));
  }
  return error;
}

/**
 * Something the library keeps. It is freed when it is closed, or when nothing holds it any
 * more; closing it twice is safe, and one that is closed cannot be passed on.
 */
class __PREFIX__Handle {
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
