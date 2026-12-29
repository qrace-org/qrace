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
  QraceControlClusterInstructions,
  QraceControlDeviceConfig,
  QraceControlFormat,
  QraceControlHardwareConfig,
} from '../generated/qrace_control/index.js';
import { checkHandle, checkText, refuse } from './arguments.js';
import { native } from './native.js';

/** The formats a document is read from, by the end of the name of a file. */
const FORMATS: Record<string, QraceControlFormat> = {
  '.json': native.QraceControlFormat.JSON,
  '.toml': native.QraceControlFormat.TOML,
  '.yaml': native.QraceControlFormat.YAML,
  '.yml': native.QraceControlFormat.YAML,
};

/** How each gate is played on each qubit of a chip: a device configuration of qblox-scheduler. */
export class DeviceConfig {
  /** @internal */
  readonly handle: QraceControlDeviceConfig;

  private constructor(handle: QraceControlDeviceConfig) {
    const type = native.QraceControlDeviceConfig;
    this.handle = checkHandle(handle, type, 'DeviceConfig', 'DeviceConfig.fromFile');
  }

  /** Reads a file by the end of its name: `.json`, `.yaml` or `.yml`. */
  static fromFile(path: string): DeviceConfig {
    const { text, format } = readDocument(path);
    return new DeviceConfig(native.deviceConfigRead(text, format));
  }

  static fromJson(text: string): DeviceConfig {
    const json = checkText(text, 'text');
    return new DeviceConfig(native.deviceConfigRead(json, native.QraceControlFormat.JSON));
  }

  static fromYaml(text: string): DeviceConfig {
    const yaml = checkText(text, 'text');
    return new DeviceConfig(native.deviceConfigRead(yaml, native.QraceControlFormat.YAML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.deviceConfigToJson(this.handle)!;
  }
}

/** The modules of a cluster, and what each output and input is wired to. */
export class HardwareConfig {
  /** @internal */
  readonly handle: QraceControlHardwareConfig;

  private constructor(handle: QraceControlHardwareConfig) {
    const type = native.QraceControlHardwareConfig;
    this.handle = checkHandle(handle, type, 'HardwareConfig', 'HardwareConfig.fromFile');
  }

  /** Reads a file by the end of its name: `.json`, `.yaml` or `.yml`. */
  static fromFile(path: string): HardwareConfig {
    const { text, format } = readDocument(path);
    return new HardwareConfig(native.hardwareConfigRead(text, format));
  }

  static fromJson(text: string): HardwareConfig {
    const json = checkText(text, 'text');
    return new HardwareConfig(native.hardwareConfigRead(json, native.QraceControlFormat.JSON));
  }

  static fromYaml(text: string): HardwareConfig {
    const yaml = checkText(text, 'text');
    return new HardwareConfig(native.hardwareConfigRead(yaml, native.QraceControlFormat.YAML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.hardwareConfigToJson(this.handle)!;
  }
}

/** What one cluster does to run a program: its settings, and what each of its sequencers plays. */
export class ClusterInstructions {
  /** @internal */
  readonly handle: QraceControlClusterInstructions;

  private constructor(handle: QraceControlClusterInstructions) {
    const type = native.QraceControlClusterInstructions;
    this.handle = checkHandle(handle, type, 'ClusterInstructions', 'compile');
  }

  /** @internal */
  static fromHandle(handle: QraceControlClusterInstructions): ClusterInstructions {
    return new ClusterInstructions(handle);
  }

  /** Reads what `toJson` gave, as in another process than compiled it. */
  static fromJson(text: string): ClusterInstructions {
    const json = checkText(text, 'text');
    return new ClusterInstructions(native.clusterInstructionsRead(json, native.QraceControlFormat.JSON));
  }

  toJson(): string {
    return native.clusterInstructionsToJson(this.handle)!;
  }
}

/** A program as instructions, for every cluster it runs on. */
export interface CompiledInstructions {
  /** The instructions of each cluster, by its name in the hardware configuration. */
  readonly clusters: ReadonlyMap<string, ClusterInstructions>;
  /**
   * What to set the local oscillators outside the clusters to, by name: `lo0.frequency`, in
   * hertz, or `lo0.power`.
   */
  readonly generic: ReadonlyMap<string, number>;
}

/**
 * The text of a file, and the format the end of its name says.
 *
 * @internal
 */
export function readDocument(path: string): { text: string; format: QraceControlFormat } {
  const extension = extname(checkText(path, 'path')).toLowerCase();
  const format = FORMATS[extension];
  if (format === undefined) {
    const known = Object.keys(FORMATS).join(', ');
    throw refuse(`the name of a file must end in one of ${known}, and not '${path}'`);
  }
  return { text: checkText(readFileSync(path, 'utf8'), `the text of '${path}'`), format };
}
