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

import { readFileSync } from 'node:fs';
import { extname } from 'node:path';

import type {
  QraceControlFormat,
  QraceTunerDeviceConfig,
  QraceTunerDeviceState,
  QraceTunerHardwareConfig,
  QraceTunerLimits,
  QraceTunerNodeConfig,
  QraceTunerSpiConfig,
} from '../generated/qrace_tuner/index.js';
import { checkHandle, checkText, refuse } from './arguments.js';
import { native } from './native.js';

/** The formats a document is read from, by the end of the name of a file. */
const FORMATS: Record<string, QraceControlFormat> = {
  '.json': native.QraceControlFormat.JSON,
  '.toml': native.QraceControlFormat.TOML,
  '.yaml': native.QraceControlFormat.YAML,
  '.yml': native.QraceControlFormat.YAML,
};
/** What some editors start a file with, and is no part of its text. */
const BYTE_ORDER_MARK = '\uFEFF';

/** What is known of the chip before it is tuned: tergite-tuner's `device_config.toml`. */
export class DeviceConfig {
  /** @internal */
  readonly handle: QraceTunerDeviceConfig;

  private constructor(handle: QraceTunerDeviceConfig) {
    this.handle = checkHandle(handle, native.QraceTunerDeviceConfig, 'DeviceConfig', 'DeviceConfig.fromFile');
  }

  /** Reads a file by the end of its name: `.toml` or `.json`. */
  static fromFile(path: string): DeviceConfig {
    const { text, format } = readDocument(path);
    return new DeviceConfig(native.deviceConfigRead(text, format));
  }

  /** Reads the text of JSON. */
  static fromJson(text: string): DeviceConfig {
    return new DeviceConfig(native.deviceConfigRead(checkText(text, 'text'), native.QraceControlFormat.JSON));
  }

  /** Reads the text of TOML. */
  static fromToml(text: string): DeviceConfig {
    return new DeviceConfig(native.deviceConfigRead(checkText(text, 'text'), native.QraceControlFormat.TOML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.deviceConfigToJson(this.handle)!;
  }
}

/** How each node is run where its defaults do not do: tergite-tuner's `node_config.toml`. */
export class NodeConfig {
  /** @internal */
  readonly handle: QraceTunerNodeConfig;

  private constructor(handle: QraceTunerNodeConfig) {
    this.handle = checkHandle(handle, native.QraceTunerNodeConfig, 'NodeConfig', 'NodeConfig.fromFile');
  }

  /** Reads a file by the end of its name: `.toml` or `.json`. */
  static fromFile(path: string): NodeConfig {
    const { text, format } = readDocument(path);
    return new NodeConfig(native.nodeConfigRead(text, format));
  }

  /** Reads the text of JSON. */
  static fromJson(text: string): NodeConfig {
    return new NodeConfig(native.nodeConfigRead(checkText(text, 'text'), native.QraceControlFormat.JSON));
  }

  /** Reads the text of TOML. */
  static fromToml(text: string): NodeConfig {
    return new NodeConfig(native.nodeConfigRead(checkText(text, 'text'), native.QraceControlFormat.TOML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.nodeConfigToJson(this.handle)!;
  }
}

/** The modules of each cluster, and what they are wired to: a hardware configuration of qblox-scheduler. */
export class HardwareConfig {
  /** @internal */
  readonly handle: QraceTunerHardwareConfig;

  private constructor(handle: QraceTunerHardwareConfig) {
    this.handle = checkHandle(handle, native.QraceTunerHardwareConfig, 'HardwareConfig', 'HardwareConfig.fromFile');
  }

  /** Reads a file by the end of its name: `.json`, `.yaml` or `.yml`. */
  static fromFile(path: string): HardwareConfig {
    const { text, format } = readDocument(path);
    return new HardwareConfig(native.hardwareConfigRead(text, format));
  }

  /** Reads the text of JSON. */
  static fromJson(text: string): HardwareConfig {
    return new HardwareConfig(native.hardwareConfigRead(checkText(text, 'text'), native.QraceControlFormat.JSON));
  }

  /** Reads the text of YAML. */
  static fromYaml(text: string): HardwareConfig {
    return new HardwareConfig(native.hardwareConfigRead(checkText(text, 'text'), native.QraceControlFormat.YAML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.hardwareConfigToJson(this.handle)!;
  }
}

/** The DAC that biases each coupler, its ramp and its limit: tergite-tuner's `spi_config.toml`. */
export class SpiConfig {
  /** @internal */
  readonly handle: QraceTunerSpiConfig;

  private constructor(handle: QraceTunerSpiConfig) {
    this.handle = checkHandle(handle, native.QraceTunerSpiConfig, 'SpiConfig', 'SpiConfig.fromFile');
  }

  /** Reads a file by the end of its name: `.toml` or `.json`. */
  static fromFile(path: string): SpiConfig {
    const { text, format } = readDocument(path);
    return new SpiConfig(native.spiConfigRead(text, format));
  }

  /** Reads the text of JSON. */
  static fromJson(text: string): SpiConfig {
    return new SpiConfig(native.spiConfigRead(checkText(text, 'text'), native.QraceControlFormat.JSON));
  }

  /** Reads the text of TOML. */
  static fromToml(text: string): SpiConfig {
    return new SpiConfig(native.spiConfigRead(checkText(text, 'text'), native.QraceControlFormat.TOML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.spiConfigToJson(this.handle)!;
  }
}

/** How far a session may go. What is beyond a limit fails its node before it is played or set. */
export class Limits {
  /** @internal */
  readonly handle: QraceTunerLimits;

  private constructor(handle: QraceTunerLimits) {
    this.handle = checkHandle(handle, native.QraceTunerLimits, 'Limits', 'Limits.fromFile');
  }

  /** Reads a file by the end of its name: `.toml` or `.json`. */
  static fromFile(path: string): Limits {
    const { text, format } = readDocument(path);
    return new Limits(native.limitsRead(text, format));
  }

  /** Reads the text of JSON. */
  static fromJson(text: string): Limits {
    return new Limits(native.limitsRead(checkText(text, 'text'), native.QraceControlFormat.JSON));
  }

  /** Reads the text of TOML. */
  static fromToml(text: string): Limits {
    return new Limits(native.limitsRead(checkText(text, 'text'), native.QraceControlFormat.TOML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.limitsToJson(this.handle)!;
  }
}

/**
 * What the nodes found of each qubit and coupler, and which nodes it is calibrated for:
 * tergite-tuner's `results.json`.
 */
export class DeviceState {
  /** @internal */
  readonly handle: QraceTunerDeviceState;

  private constructor(handle: QraceTunerDeviceState) {
    this.handle = checkHandle(handle, native.QraceTunerDeviceState, 'DeviceState', 'DeviceState.fromFile');
  }

  /** @internal */
  static fromHandle(handle: QraceTunerDeviceState): DeviceState {
    return new DeviceState(handle);
  }

  /** Reads a file by the end of its name: `.toml` or `.json`. */
  static fromFile(path: string): DeviceState {
    const { text, format } = readDocument(path);
    return new DeviceState(native.deviceStateRead(text, format));
  }

  /** Reads the text of JSON. */
  static fromJson(text: string): DeviceState {
    return new DeviceState(native.deviceStateRead(checkText(text, 'text'), native.QraceControlFormat.JSON));
  }

  /** Reads the text of TOML. */
  static fromToml(text: string): DeviceState {
    return new DeviceState(native.deviceStateRead(checkText(text, 'text'), native.QraceControlFormat.TOML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.deviceStateToJson(this.handle)!;
  }

  /** Its text as a calibration seed file, `calibration.seed.toml`, which qrace-runner starts from. */
  toCalibrationSeed(): string {
    return native.deviceStateToCalibrationSeed(this.handle)!;
  }
}

/** The text of a file, and the format the end of its name says. */
function readDocument(path: string): { text: string; format: QraceControlFormat } {
  const extension = extname(checkText(path, 'path')).toLowerCase();
  const format = FORMATS[extension];
  if (format === undefined) {
    const known = Object.keys(FORMATS).join(', ');
    throw refuse(`the name of a file must end in one of ${known}, and not '${path}'`);
  }
  const text = checkText(readFileSync(path, 'utf8'), `the text of '${path}'`);
  return { text: text.startsWith(BYTE_ORDER_MARK) ? text.slice(1) : text, format };
}
