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

// A program that does not name the types of `using` gets them with the package.
/// <reference lib="esnext.disposable" preserve="true" />

/** A chip behind an emulated cluster and SPI racks, to run programs on without hardware. */

import type {
  RfqTwin,
  RfqTwinChip,
  RfqTwinModuleType,
  RfqTwinWiring,
} from '../generated/rfqontrol_twin/index.js';
import {
  checkBigCount,
  checkCount,
  checkHandle,
  checkInstance,
  checkOptions,
  checkText,
  describe,
  refuse,
} from './arguments.js';
import { readDocument } from './documents.js';
import { loadTwin } from './native.js';

const native = loadTwin();

/** The names `TwinOptions` has. */
const OPTION_NAMES = ['cluster', 'port', 'seed', 'modules'];
const MAX_PORT = 65_535;
/** The number the C ABI has for each type of module. */
const MODULE_TYPES: Record<ModuleType, RfqTwinModuleType> = {
  QCM: native.RfqTwinModuleType.QCM,
  QCM_RF: native.RfqTwinModuleType.QCM_RF,
  QRM: native.RfqTwinModuleType.QRM,
  QRM_RF: native.RfqTwinModuleType.QRM_RF,
  QTM: native.RfqTwinModuleType.QTM,
};

/** The type of a module of a cluster. */
export type ModuleType = 'QCM' | 'QCM_RF' | 'QRM' | 'QRM_RF' | 'QTM';

/** How a twin is started. */
export interface TwinOptions {
  /** The name the wiring gives the cluster: `'cluster'` if left out. */
  cluster?: string;
  /** The port the cluster listens on: a free one if left out. */
  port?: number;
  /** What its noise starts from: the seed of the chip if left out. */
  seed?: number | bigint;
  /**
   * The module in a slot, where the wiring would have another. Any other slot the wiring names
   * has the module it needs.
   */
  modules?: ReadonlyMap<number, ModuleType>;
}

/** The transmons, resonators and couplers of a chip. */
export class Chip {
  /** @internal */
  readonly handle: RfqTwinChip;

  private constructor(handle: RfqTwinChip) {
    this.handle = checkHandle(handle, native.RfqTwinChip, 'Chip', 'Chip.fromFile');
  }

  /** Reads a file by the end of its name: `.toml`, `.json`, `.yaml` or `.yml`. */
  static fromFile(path: string): Chip {
    const { text, format } = readDocument(path);
    return new Chip(native.chipRead(text, format));
  }

  static fromToml(text: string): Chip {
    return new Chip(native.chipRead(checkText(text, 'text'), native.RfqFormat.TOML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.chipToJson(this.handle)!;
  }
}

/** Which output and input of which instrument drives and reads each part of a chip. */
export class Wiring {
  /** @internal */
  readonly handle: RfqTwinWiring;

  private constructor(handle: RfqTwinWiring) {
    this.handle = checkHandle(handle, native.RfqTwinWiring, 'Wiring', 'Wiring.fromFile');
  }

  /** Reads a file by the end of its name: `.toml`, `.json`, `.yaml` or `.yml`. */
  static fromFile(path: string): Wiring {
    const { text, format } = readDocument(path);
    return new Wiring(native.wiringRead(text, format));
  }

  static fromToml(text: string): Wiring {
    return new Wiring(native.wiringRead(checkText(text, 'text'), native.RfqFormat.TOML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.wiringToJson(this.handle)!;
  }
}

/**
 * A running twin, whose instruments are connected to as real ones are. It is stopped by `stop`,
 * or at the end of the block it is declared in with `using`.
 */
export class Twin implements Disposable {
  readonly #handle: RfqTwin;
  /** Where the cluster listens, for `Cluster.connect`. */
  readonly clusterAddress: string;
  /** Where each SPI rack listens, by its name. */
  readonly rackAddresses: ReadonlyMap<string, string>;

  private constructor(handle: RfqTwin) {
    this.#handle = checkHandle(handle, native.RfqTwin, 'Twin', 'Twin.start');
    const addresses = native.getAddresses(handle);
    this.clusterAddress = addresses.cluster!;
    this.rackAddresses = new Map(addresses.racks.map((rack) => [rack.name!, rack.address!]));
  }

  /** Starts a chip behind the instruments that the wiring names. */
  static async start(chip: Chip, wiring: Wiring, options: TwinOptions = {}): Promise<Twin> {
    const chipHandle = checkInstance(chip, Chip, 'chip').handle;
    const wiringHandle = checkInstance(wiring, Wiring, 'wiring').handle;
    return new Twin(await native.start(chipHandle, wiringHandle, readOptions(options)));
  }

  /** Stops the twin: its instruments take no more connections. Stopping it twice does nothing. */
  stop(): void {
    this.#handle.close();
  }

  [Symbol.dispose](): void {
    this.stop();
  }
}

/** The options as the C ABI takes them. */
function readOptions(options: TwinOptions) {
  checkOptions(options, 'options', OPTION_NAMES);
  const { cluster, port = 0, seed, modules = new Map() } = options;
  return {
    ...(cluster !== undefined && { cluster: checkText(cluster, 'cluster') }),
    ...(seed !== undefined && { seed: checkBigCount(seed, 'seed') }),
    port: checkCount(port, 'port', MAX_PORT),
    modules: readModules(modules),
    otherClusters: [],
  };
}

function readModules(modules: ReadonlyMap<number, ModuleType>) {
  checkInstance(modules, Map, 'modules');
  const read = [];
  for (const [slot, type] of modules) {
    const moduleType = MODULE_TYPES[type];
    if (moduleType === undefined) {
      const known = Object.keys(MODULE_TYPES).join(', ');
      throw refuse(`the type of a module is one of ${known}, and not ${describe(type)}`);
    }
    read.push({ slot: checkCount(slot, 'a slot'), moduleType });
  }
  return read;
}
