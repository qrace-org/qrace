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

/** What a chip and its wiring are made of, and how they go to the twin's library and back. */

import type {
  QraceTwinChipValues,
  QraceTwinConnector,
  QraceTwinCoupler,
  QraceTwinFeedline,
  QraceTwinFluxLine,
  QraceTwinTransmon,
  QraceTwinWiringValues,
} from '../generated/qrace_twin/index.js';
import { checkBigCount, checkList, checkOptions, checkPlainObject } from './arguments.js';
import { loadTwin } from './native.js';

const native = loadTwin();

const CHIP_NAMES = ['transmons', 'resonators', 'couplers', 'staticZz', 'noiseSeed', 'fluxPhaseBins'];
const TRANSMON_NAMES = [
  'frequency',
  'anharmonicity',
  'rabiFrequency',
  't1',
  't2',
  'phaseDirection',
  'residualPopulation',
  'frequencyDrift',
];
const RESONATOR_NAMES = [
  'frequency',
  'dispersiveShift',
  'bareFrequency',
  'criticalAmplitude',
  'internalQuality',
  'couplingQuality',
];
const COUPLER_NAMES = [
  'transmons',
  'maxFrequency',
  'anharmonicity',
  'couplings',
  'fluxPerAmplitude',
  'asymmetry',
  'directCoupling',
  't1',
  't2',
  'fluxOffset',
  'fluxPerCurrent',
];
const WIRING_NAMES = ['drives', 'feedlines', 'fluxes', 'biases', 'crosstalk', 'synq'];
const CONNECTOR_NAMES = ['component', 'slot', 'index', 'gain'];
const FEEDLINE_NAMES = ['transmons', 'source', 'sink', 'noise', 'delay'];
const FLUX_LINE_NAMES = ['port', 'mixerFrequency'];
const BIAS_LINE_NAMES = ['component', 'module', 'dac', 'resistance'];
const CROSSTALK_NAMES = ['line', 'transmon', 'gain', 'phase'];

/** Where the carrier of a transmon's drive goes by a positive phase shift. */
export type PhaseDirection = 'ahead' | 'behind';

/** A fixed-frequency transmon, as it is, not as its calibration finds it. */
export interface Transmon {
  /** Of the transition from |0> to |1>, in Hz. */
  readonly frequency: number;
  /** The frequency of |1> to |2> less that of |0> to |1>, in Hz; below 0. */
  readonly anharmonicity: number;
  /** The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip. */
  readonly rabiFrequency: number;
  /** The relaxation time, in seconds. */
  readonly t1: number;
  /** The dephasing time, in seconds: at most twice `t1`. */
  readonly t2: number;
  /** `'behind'` if left out. */
  readonly phaseDirection?: PhaseDirection;
  /** The population of |1> that it relaxes to, from 0 up to 0.5: 0 if left out. */
  readonly residualPopulation?: number;
  /** How far its frequency wanders, in Hz over the square root of a second: 0 if left out. */
  readonly frequencyDrift?: number;
}

/** A transmon's readout resonator, a hanger on its feedline. */
export interface Resonator {
  /** Of its dip with its transmon in |0>, at a weak readout, in Hz. */
  readonly frequency: number;
  /** The shift of its dip, in Hz, with its transmon in |1>. */
  readonly dispersiveShift: number;
  /** Of its dip at a readout too strong for the transmon to shift it, in Hz. */
  readonly bareFrequency: number;
  /** The amplitude at the chip at which its dip is half way to its bare frequency. */
  readonly criticalAmplitude: number;
  readonly internalQuality: number;
  readonly couplingQuality: number;
}

/** A flux-tunable coupler between two transmons. What is left out is 0, or none for a time. */
export interface Coupler {
  /** The names of the two transmons it couples. */
  readonly transmons: readonly [string, string];
  /** Of its transition from |0> to |1> at zero flux, in Hz. */
  readonly maxFrequency: number;
  /** In Hz; negative for a transmon. */
  readonly anharmonicity: number;
  /** Its exchange coupling to each of its transmons, in their order, in Hz. */
  readonly couplings: readonly [number, number];
  /** The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip. */
  readonly fluxPerAmplitude: number;
  /** Of its SQUID's junctions, from 0 to 1. */
  readonly asymmetry?: number;
  /** The exchange coupling between its transmons themselves, in Hz. */
  readonly directCoupling?: number;
  /** Its relaxation time, in seconds: it does not decay if left out. */
  readonly t1?: number;
  /** Its dephasing time, in seconds: given with its `t1`, and at most twice it. */
  readonly t2?: number;
  /** Its flux, in flux quanta, without a current or a pulse. */
  readonly fluxOffset?: number;
  /** The flux, in flux quanta, of an ampere of DC current. */
  readonly fluxPerCurrent?: number;
}

/** What a chip is made of. */
export interface ChipValues {
  /** Each transmon, by name. */
  readonly transmons: Readonly<Record<string, Transmon>>;
  /** The resonator of each transmon, by the transmon's name. */
  readonly resonators: Readonly<Record<string, Resonator>>;
  /** Each coupler, by name, between two of the transmons: none if left out. */
  readonly couplers?: Readonly<Record<string, Coupler>>;
  /** Whether two driven transmons pick up the static ZZ of the coupler between them: they do if left out. */
  readonly staticZz?: boolean | undefined;
  /** Seeds what each reading finds and its noise: fresh for each twin if left out. */
  readonly noiseSeed?: number | bigint | undefined;
  /** How many bins a turn of a flux pulse's carrier phase is rounded to: exact if left out. */
  readonly fluxPhaseBins?: number | undefined;
}

/** An RF output or input of a module of a cluster, and the gain of the cable on it. */
export interface Connector {
  /** The name of the cluster. */
  readonly component: string;
  /** The slot of the module, from 1 to 20. */
  readonly slot: number;
  /** The index of the output or the input on the module. */
  readonly index: number;
  /** The gain of the cable in dB: 0 if left out. */
  readonly gain?: number;
}

/** A readout feedline: the resonators hanging on it, and where it meets the cluster. */
export interface Feedline {
  /** The names of the transmons whose resonators hang on it; at least one. */
  readonly transmons: readonly string[];
  /** The output that drives it. */
  readonly source: Connector;
  /** The input it reaches. */
  readonly sink: Connector;
  /** The standard deviation of what the input averages over a microsecond: 0 if left out. */
  readonly noise?: number;
  /** The time of flight from its output to its input, in ns: 0 if left out. */
  readonly delay?: number;
}

/** A coupler's flux line: the output that drives it, through a mixer if the output is RF. */
export interface FluxLine {
  readonly port: Connector;
  /** The frequency of the local oscillator that mixes an RF output down, in Hz. */
  readonly mixerFrequency?: number;
}

/** A coupler's DC bias: an output of a module of an SPI rack, whose current it takes. */
export interface BiasLine {
  /** The name of the rack. */
  readonly component: string;
  /** The module's address in the rack, from 1 to 15. */
  readonly module: number;
  /** The output's index on the module. */
  readonly dac: number;
  /** The resistance, in ohms, that turns the voltage of a D5a into a current. */
  readonly resistance?: number;
}

/** What a transmon's drive line plays that also reaches another transmon. */
export interface Crosstalk {
  /** The transmon whose drive line it is. */
  readonly line: string;
  /** The transmon it also reaches. */
  readonly transmon: string;
  /** Its amplitude at that transmon, against the line's at its own. */
  readonly gain: number;
  /** How far its carrier is ahead there, in degrees: 0 if left out. */
  readonly phase?: number;
}

/** How the instruments are wired to a chip. */
export interface WiringValues {
  /** The output that drives each transmon's drive line, by transmon name. */
  readonly drives: Readonly<Record<string, Connector>>;
  readonly feedlines: readonly Feedline[];
  /** The flux line of each coupler, by coupler name. */
  readonly fluxes?: Readonly<Record<string, FluxLine>>;
  /** The DC bias of each coupler, by coupler name. */
  readonly biases?: Readonly<Record<string, BiasLine>>;
  readonly crosstalk?: readonly Crosstalk[];
  /** The clusters that SYNQ cables join, by name. */
  readonly synq?: readonly string[];
}

/**
 * The values of a chip as the C ABI takes them.
 *
 * @internal
 */
export function writeChip(values: ChipValues): QraceTwinChipValues {
  checkOptions(values, 'a chip', CHIP_NAMES);
  const { transmons, resonators, couplers = {}, staticZz, noiseSeed, fluxPhaseBins } = values;
  return {
    transmons: writeNamed(transmons, 'transmons', writeTransmon),
    resonators: writeNamed(resonators, 'resonators', (resonator, name) => {
      checkOptions(resonator, `the resonator of '${name}'`, RESONATOR_NAMES);
      return { name, ...resonator };
    }),
    couplers: writeNamed(couplers, 'couplers', writeCoupler),
    ...(staticZz !== undefined && { staticZz }),
    ...(noiseSeed !== undefined && { noiseSeed: checkBigCount(noiseSeed, 'noiseSeed') }),
    ...(fluxPhaseBins !== undefined && { fluxPhaseBins }),
  };
}

/**
 * The values of a chip as a program has them, with what was left out.
 *
 * @internal
 */
export function readChip(values: QraceTwinChipValues): ChipValues {
  const { staticZz, noiseSeed, fluxPhaseBins } = values;
  const chip = {
    transmons: readNamed(values.transmons, ({ phaseDirection, ...transmon }) => ({
      ...transmon,
      phaseDirection: phaseDirection === native.QraceTwinPhaseDirection.AHEAD ? 'ahead' : 'behind',
    })),
    resonators: readNamed(values.resonators, (resonator) => resonator),
    couplers: readNamed(values.couplers, (coupler) => coupler),
    ...(staticZz !== undefined && { staticZz }),
    ...(noiseSeed !== undefined && { noiseSeed }),
    ...(fluxPhaseBins !== undefined && { fluxPhaseBins }),
  };
  // The generated types cannot say that a text the library was given is there when it is read.
  return chip as unknown as ChipValues;
}

/**
 * The values of a wiring as the C ABI takes them.
 *
 * @internal
 */
export function writeWiring(values: WiringValues): QraceTwinWiringValues {
  checkOptions(values, 'a wiring', WIRING_NAMES);
  const { drives, feedlines, fluxes = {}, biases = {}, crosstalk = [], synq = [] } = values;
  return {
    drives: writeNamed(drives, 'drives', (connector, transmon) => ({
      transmon,
      connector: writeConnector(connector, `the drive of '${transmon}'`),
    })),
    feedlines: checkList(feedlines, 'feedlines').map((line) => writeFeedline(line as Feedline)),
    fluxes: writeNamed(fluxes, 'fluxes', writeFluxLine),
    biases: writeNamed(biases, 'biases', (bias, coupler) => {
      checkOptions(bias, `the bias of '${coupler}'`, BIAS_LINE_NAMES);
      return { coupler, ...bias };
    }),
    crosstalk: checkList(crosstalk, 'crosstalk').map((leak) => {
      checkOptions(leak, 'a crosstalk', CROSSTALK_NAMES);
      const { phase = 0 } = leak as Crosstalk;
      return { ...(leak as Crosstalk), phase };
    }),
    synq: [...checkList(synq, 'synq')] as string[],
  };
}

/**
 * The values of a wiring as a program has them, with what was left out.
 *
 * @internal
 */
export function readWiring(values: QraceTwinWiringValues): Required<WiringValues> {
  const wiring = {
    drives: Object.fromEntries(values.drives.map((drive) => [drive.transmon!, drive.connector])),
    feedlines: values.feedlines.map((line) => ({ ...line, delay: Number(line.delay) })),
    fluxes: Object.fromEntries(values.fluxes.map(({ coupler, ...line }) => [coupler!, line])),
    biases: Object.fromEntries(values.biases.map(({ coupler, ...bias }) => [coupler!, bias])),
    crosstalk: values.crosstalk,
    synq: values.synq,
  };
  // As for a chip: what the library was given is there when it is read.
  return wiring as unknown as Required<WiringValues>;
}

/** Each value of an object written by name, as the list of them that the C ABI takes. */
function writeNamed<T, U>(
  values: Readonly<Record<string, T>>,
  name: string,
  write: (value: T, name: string) => U,
): U[] {
  const named = checkPlainObject(values, name) as Record<string, T>;
  return Object.entries(named).map(([key, value]) => write(value, key));
}

/** A list of the C ABI whose values each have a `name`, as an object of them by name. */
function readNamed<T extends { name?: string }, U>(
  values: T[],
  read: (value: Omit<T, 'name'>) => U,
): Record<string, U> {
  return Object.fromEntries(values.map(({ name, ...value }) => [name!, read(value)]));
}

function writeTransmon(transmon: Transmon, name: string): QraceTwinTransmon {
  checkOptions(transmon, `the transmon '${name}'`, TRANSMON_NAMES);
  const { phaseDirection = 'behind', residualPopulation = 0, frequencyDrift = 0 } = transmon;
  const directions = native.QraceTwinPhaseDirection;
  return {
    ...transmon,
    name,
    phaseDirection: phaseDirection === 'ahead' ? directions.AHEAD : directions.BEHIND,
    residualPopulation,
    frequencyDrift,
  };
}

function writeCoupler(coupler: Coupler, name: string): QraceTwinCoupler {
  checkOptions(coupler, `the coupler '${name}'`, COUPLER_NAMES);
  const { asymmetry = 0, directCoupling = 0, fluxOffset = 0, fluxPerCurrent = 0 } = coupler;
  const [transmons, couplings] = [[...coupler.transmons], [...coupler.couplings]];
  const filled = { asymmetry, directCoupling, fluxOffset, fluxPerCurrent };
  return { ...coupler, ...filled, name, transmons, couplings };
}

function writeConnector(connector: Connector, name: string): QraceTwinConnector {
  checkOptions(connector, name, CONNECTOR_NAMES);
  const { gain = 0 } = connector;
  return { ...connector, gain };
}

function writeFluxLine(line: FluxLine, coupler: string): QraceTwinFluxLine {
  checkOptions(line, `the flux line of '${coupler}'`, FLUX_LINE_NAMES);
  const { port, mixerFrequency } = line;
  const connector = writeConnector(port, `the port of the flux line of '${coupler}'`);
  return { coupler, port: connector, ...(mixerFrequency !== undefined && { mixerFrequency }) };
}

function writeFeedline(line: Feedline): QraceTwinFeedline {
  checkOptions(line, 'a feedline', FEEDLINE_NAMES);
  const { transmons, source, sink, noise = 0, delay = 0 } = line;
  return {
    transmons: [...checkList(transmons, 'the transmons of a feedline')] as string[],
    source: writeConnector(source, 'the source of a feedline'),
    sink: writeConnector(sink, 'the sink of a feedline'),
    noise,
    delay: checkBigCount(delay, 'the delay of a feedline'),
  };
}
