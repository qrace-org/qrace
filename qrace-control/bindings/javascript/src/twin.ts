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

// A program that does not name the types of `using` gets them with the package.
/// <reference lib="esnext.disposable" preserve="true" />

/** A digital twin of the instruments, the wiring and the chip, to run programs on without hardware. */

import type {
  QraceControlTwin,
  QraceTwinChip,
  QraceTwinModuleType,
  QraceTwinWiring,
} from '../generated/qrace_twin/index.js';
import {
  callLayer,
  checkBigCount,
  checkCount,
  checkHandle,
  checkInstance,
  checkOptions,
  checkPlainObject,
  checkText,
  describe,
  refuse,
} from './arguments.js';
import { readDocument } from './documents.js';
import { loadTwin } from './native.js';
import {
  type BiasLine,
  type ChipValues,
  type Connector,
  type Coupler,
  type Crosstalk,
  type Feedline,
  type FluxLine,
  readChip,
  readWiring,
  type Resonator,
  type Transmon,
  type WiringValues,
  writeChip,
  writeWiring,
} from './twin-values.js';

export type {
  BiasLine,
  ChipValues,
  Connector,
  Coupler,
  Crosstalk,
  Feedline,
  FluxLine,
  PhaseDirection,
  Resonator,
  Transmon,
  WiringValues,
} from './twin-values.js';

const native = loadTwin();

/** The names `TwinOptions` has. */
const OPTION_NAMES = ['cluster', 'port', 'seed', 'modules', 'idn', 'otherClusters'];
/** The names an `OtherCluster` has. */
const OTHER_CLUSTER_NAMES = ['port', 'modules'];
const MAX_PORT = 65_535;
/** The number the C ABI has for each type of module. */
const MODULE_TYPES: Record<ModuleType, QraceTwinModuleType> = {
  QCM: native.QraceTwinModuleType.QCM,
  QCM_RF: native.QraceTwinModuleType.QCM_RF,
  QRM: native.QraceTwinModuleType.QRM,
  QRM_RF: native.QraceTwinModuleType.QRM_RF,
  QTM: native.QraceTwinModuleType.QTM,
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
  /** What the cluster answers to `*IDN?`. */
  idn?: string;
  /** The further clusters the wiring names, each by its name. */
  otherClusters?: Readonly<Record<string, OtherCluster>>;
}

/** How a further cluster of a twin of several is started, besides `cluster`. */
export interface OtherCluster {
  /** The port it listens on: a free one if left out. */
  port?: number;
  /** The module in a slot, where the wiring would have another. */
  modules?: ReadonlyMap<number, ModuleType>;
}

/** The transmons, resonators and couplers of a chip. It is made of values, or read. */
export class Chip {
  /** @internal */
  readonly handle: QraceTwinChip;
  /** Each transmon, by name. */
  readonly transmons: Readonly<Record<string, Transmon>>;
  /** The resonator of each transmon, by the transmon's name. */
  readonly resonators: Readonly<Record<string, Resonator>>;
  /** Each coupler, by name. */
  readonly couplers: Readonly<Record<string, Coupler>>;
  readonly staticZz: boolean | undefined;
  readonly noiseSeed: number | bigint | undefined;
  readonly fluxPhaseBins: number | undefined;

  /** Makes a chip of its values, which the library checks. */
  constructor(values: ChipValues);
  /** @internal */
  constructor(handle: QraceTwinChip);
  constructor(given: ChipValues | QraceTwinChip) {
    const isHandle = given instanceof native.QraceTwinChip;
    this.handle = isHandle ? given : callLayer(() => native.chipNew(writeChip(given)));
    const values = readChip(native.chipGetValues(this.handle));
    this.transmons = values.transmons;
    this.resonators = values.resonators;
    this.couplers = values.couplers ?? {};
    this.staticZz = values.staticZz;
    this.noiseSeed = values.noiseSeed;
    this.fluxPhaseBins = values.fluxPhaseBins;
  }

  /** Reads a file by the end of its name: `.toml`, `.json`, `.yaml` or `.yml`. */
  static fromFile(path: string): Chip {
    const { text, format } = readDocument(path);
    return new Chip(native.chipRead(text, format));
  }

  static fromToml(text: string): Chip {
    return new Chip(native.chipRead(checkText(text, 'text'), native.QraceControlFormat.TOML));
  }

  static fromJson(text: string): Chip {
    return new Chip(native.chipRead(checkText(text, 'text'), native.QraceControlFormat.JSON));
  }

  static fromYaml(text: string): Chip {
    return new Chip(native.chipRead(checkText(text, 'text'), native.QraceControlFormat.YAML));
  }

  /** What was read, as the text of JSON. */
  toJson(): string {
    return native.chipToJson(this.handle)!;
  }
}

/**
 * Which output and input of which instrument drives and reads each part of a chip. It is made of
 * values, or read.
 */
export class Wiring {
  /** @internal */
  readonly handle: QraceTwinWiring;
  /** The output that drives each transmon's drive line, by transmon name. */
  readonly drives: Readonly<Record<string, Connector>>;
  readonly feedlines: readonly Feedline[];
  /** The flux line of each coupler, by coupler name. */
  readonly fluxes: Readonly<Record<string, FluxLine>>;
  /** The DC bias of each coupler, by coupler name. */
  readonly biases: Readonly<Record<string, BiasLine>>;
  readonly crosstalk: readonly Crosstalk[];
  /** The clusters that SYNQ cables join, by name. */
  readonly synq: readonly string[];

  /** Makes a wiring of its values, which the library checks. */
  constructor(values: WiringValues);
  /** @internal */
  constructor(handle: QraceTwinWiring);
  constructor(given: WiringValues | QraceTwinWiring) {
    const isHandle = given instanceof native.QraceTwinWiring;
    this.handle = isHandle ? given : callLayer(() => native.wiringNew(writeWiring(given)));
    const values = readWiring(native.wiringGetValues(this.handle));
    this.drives = values.drives;
    this.feedlines = values.feedlines;
    this.fluxes = values.fluxes;
    this.biases = values.biases;
    this.crosstalk = values.crosstalk;
    this.synq = values.synq;
  }

  /** Reads a file by the end of its name: `.toml`, `.json`, `.yaml` or `.yml`. */
  static fromFile(path: string): Wiring {
    const { text, format } = readDocument(path);
    return new Wiring(native.wiringRead(text, format));
  }

  static fromToml(text: string): Wiring {
    return new Wiring(native.wiringRead(checkText(text, 'text'), native.QraceControlFormat.TOML));
  }

  static fromJson(text: string): Wiring {
    return new Wiring(native.wiringRead(checkText(text, 'text'), native.QraceControlFormat.JSON));
  }

  static fromYaml(text: string): Wiring {
    return new Wiring(native.wiringRead(checkText(text, 'text'), native.QraceControlFormat.YAML));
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
  readonly #handle: QraceControlTwin;
  /** Where the cluster listens, for `Cluster.connect`. */
  readonly clusterAddress: string;
  /** Where each further cluster listens, by its name. */
  readonly otherClusterAddresses: ReadonlyMap<string, string>;
  /** Where each SPI rack listens, by its name, for `SpiRack.connect`. */
  readonly rackAddresses: ReadonlyMap<string, string>;

  private constructor(handle: QraceControlTwin) {
    this.#handle = checkHandle(handle, native.QraceControlTwin, 'Twin', 'Twin.start');
    const addresses = native.getAddresses(handle);
    this.clusterAddress = addresses.cluster!;
    const others = addresses.otherClusters.map((other) => [other.name!, other.address!] as const);
    this.otherClusterAddresses = new Map(others);
    this.rackAddresses = new Map(addresses.racks.map((rack) => [rack.name!, rack.address!]));
  }

  /** Starts the chip and the instruments that the wiring names. */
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
  const { cluster, port = 0, seed, modules = new Map(), idn, otherClusters = {} } = options;
  return {
    ...(cluster !== undefined && { cluster: checkText(cluster, 'cluster') }),
    ...(seed !== undefined && { seed: checkBigCount(seed, 'seed') }),
    ...(idn !== undefined && { idn: checkText(idn, 'idn') }),
    port: checkCount(port, 'port', MAX_PORT),
    modules: readModules(modules),
    otherClusters: readOtherClusters(otherClusters),
  };
}

function readOtherClusters(clusters: Readonly<Record<string, OtherCluster>>) {
  const named = Object.entries(checkPlainObject(clusters, 'otherClusters'));
  return named.map(([name, cluster]) => {
    checkOptions(cluster, `the cluster '${name}'`, OTHER_CLUSTER_NAMES);
    const { port = 0, modules = new Map() } = cluster as OtherCluster;
    return { name, port: checkCount(port, 'port', MAX_PORT), modules: readModules(modules) };
  });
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
