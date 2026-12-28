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

import { readFileSync } from 'node:fs';
import { extname } from 'node:path';

import type {
  RfqFormat,
  RfqTunerDeviceConfig,
  RfqTunerDeviceState,
  RfqTunerHardwareConfig,
  RfqTunerNodeConfig,
  RfqTunerSpiConfig,
} from '../generated/rfqontrol_tuner/index.js';
import { checkHandle, checkText, refuse } from './arguments.js';
import { native } from './native.js';

/** The formats a document is read from, by the end of the name of a file. */
const FORMATS: Record<string, RfqFormat> = {
  '.json': native.RfqFormat.JSON,
  '.toml': native.RfqFormat.TOML,
  '.yaml': native.RfqFormat.YAML,
  '.yml': native.RfqFormat.YAML,
};
/** What some editors start a file with, and is no part of its text. */
const BYTE_ORDER_MARK = '\uFEFF';

/** What is known of the chip before it is tuned: tergite-tuner's `device_config.toml`. */
export class DeviceConfig {
  /** @internal */
  readonly handle: RfqTunerDeviceConfig;

  private constructor(handle: RfqTunerDeviceConfig) {
    this.handle = checkHandle(handle, native.RfqTunerDeviceConfig, 'DeviceConfig', 'DeviceConfig.fromFile');
  }

  /** Reads a file by the end of its name: `.toml` or `.json`. */
  static fromFile(path: string): DeviceConfig {
    const { text, format } = readDocument(path);
    return new DeviceConfig(native.deviceConfigRead(text, format));
  }

  /** Reads the text of JSON. */
  static fromJson(text: string): DeviceConfig {
    return new DeviceConfig(native.deviceConfigRead(checkText(text, 'text'), native.RfqFormat.JSON));
  }

  /** Reads the text of TOML. */
  static fromToml(text: string): DeviceConfig {
    return new DeviceConfig(native.deviceConfigRead(checkText(text, 'text'), native.RfqFormat.TOML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.deviceConfigToJson(this.handle)!;
  }
}

/** How each node is run where its defaults do not do: tergite-tuner's `node_config.toml`. */
export class NodeConfig {
  /** @internal */
  readonly handle: RfqTunerNodeConfig;

  private constructor(handle: RfqTunerNodeConfig) {
    this.handle = checkHandle(handle, native.RfqTunerNodeConfig, 'NodeConfig', 'NodeConfig.fromFile');
  }

  /** Reads a file by the end of its name: `.toml` or `.json`. */
  static fromFile(path: string): NodeConfig {
    const { text, format } = readDocument(path);
    return new NodeConfig(native.nodeConfigRead(text, format));
  }

  /** Reads the text of JSON. */
  static fromJson(text: string): NodeConfig {
    return new NodeConfig(native.nodeConfigRead(checkText(text, 'text'), native.RfqFormat.JSON));
  }

  /** Reads the text of TOML. */
  static fromToml(text: string): NodeConfig {
    return new NodeConfig(native.nodeConfigRead(checkText(text, 'text'), native.RfqFormat.TOML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.nodeConfigToJson(this.handle)!;
  }
}

/** The modules of each cluster, and what they are wired to: a hardware configuration of qblox-scheduler. */
export class HardwareConfig {
  /** @internal */
  readonly handle: RfqTunerHardwareConfig;

  private constructor(handle: RfqTunerHardwareConfig) {
    this.handle = checkHandle(handle, native.RfqTunerHardwareConfig, 'HardwareConfig', 'HardwareConfig.fromFile');
  }

  /** Reads a file by the end of its name: `.json`, `.yaml` or `.yml`. */
  static fromFile(path: string): HardwareConfig {
    const { text, format } = readDocument(path);
    return new HardwareConfig(native.hardwareConfigRead(text, format));
  }

  /** Reads the text of JSON. */
  static fromJson(text: string): HardwareConfig {
    return new HardwareConfig(native.hardwareConfigRead(checkText(text, 'text'), native.RfqFormat.JSON));
  }

  /** Reads the text of YAML. */
  static fromYaml(text: string): HardwareConfig {
    return new HardwareConfig(native.hardwareConfigRead(checkText(text, 'text'), native.RfqFormat.YAML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.hardwareConfigToJson(this.handle)!;
  }
}

/** The DAC that biases each coupler, its ramp and its limit: tergite-tuner's `spi_config.toml`. */
export class SpiConfig {
  /** @internal */
  readonly handle: RfqTunerSpiConfig;

  private constructor(handle: RfqTunerSpiConfig) {
    this.handle = checkHandle(handle, native.RfqTunerSpiConfig, 'SpiConfig', 'SpiConfig.fromFile');
  }

  /** Reads a file by the end of its name: `.toml` or `.json`. */
  static fromFile(path: string): SpiConfig {
    const { text, format } = readDocument(path);
    return new SpiConfig(native.spiConfigRead(text, format));
  }

  /** Reads the text of JSON. */
  static fromJson(text: string): SpiConfig {
    return new SpiConfig(native.spiConfigRead(checkText(text, 'text'), native.RfqFormat.JSON));
  }

  /** Reads the text of TOML. */
  static fromToml(text: string): SpiConfig {
    return new SpiConfig(native.spiConfigRead(checkText(text, 'text'), native.RfqFormat.TOML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.spiConfigToJson(this.handle)!;
  }
}

/**
 * What the nodes found of each qubit and coupler, and which nodes it is calibrated for:
 * tergite-tuner's `results.json`.
 */
export class DeviceState {
  /** @internal */
  readonly handle: RfqTunerDeviceState;

  private constructor(handle: RfqTunerDeviceState) {
    this.handle = checkHandle(handle, native.RfqTunerDeviceState, 'DeviceState', 'DeviceState.fromFile');
  }

  /** @internal */
  static fromHandle(handle: RfqTunerDeviceState): DeviceState {
    return new DeviceState(handle);
  }

  /** Reads a file by the end of its name: `.toml` or `.json`. */
  static fromFile(path: string): DeviceState {
    const { text, format } = readDocument(path);
    return new DeviceState(native.deviceStateRead(text, format));
  }

  /** Reads the text of JSON. */
  static fromJson(text: string): DeviceState {
    return new DeviceState(native.deviceStateRead(checkText(text, 'text'), native.RfqFormat.JSON));
  }

  /** Reads the text of TOML. */
  static fromToml(text: string): DeviceState {
    return new DeviceState(native.deviceStateRead(checkText(text, 'text'), native.RfqFormat.TOML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.deviceStateToJson(this.handle)!;
  }
}

/** The text of a file, and the format the end of its name says. */
function readDocument(path: string): { text: string; format: RfqFormat } {
  const extension = extname(checkText(path, 'path')).toLowerCase();
  const format = FORMATS[extension];
  if (format === undefined) {
    const known = Object.keys(FORMATS).join(', ');
    throw refuse(`the name of a file must end in one of ${known}, and not '${path}'`);
  }
  const text = checkText(readFileSync(path, 'utf8'), `the text of '${path}'`);
  return { text: text.startsWith(BYTE_ORDER_MARK) ? text.slice(1) : text, format };
}
