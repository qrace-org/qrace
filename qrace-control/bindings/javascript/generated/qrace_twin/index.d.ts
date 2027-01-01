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

/** The version of the library this was generated from. */
export declare const version: string;

/**
 * Something the library keeps. It is freed when it is closed, or when nothing holds it
 * any more; closing it twice is safe, and one that is closed cannot be passed on.
 */
export declare class QraceTwinHandle {
  protected constructor(native: never);
  readonly isClosed: boolean;
  /** Frees it now, or when the calls that are using it have returned. */
  close(): void;
  [Symbol.dispose](): void;
}

/**
 * How the text of a chip or a wiring is written. Defined alike in `qrace_control.h`.
 */
export declare const QraceControlFormat: {
  readonly JSON: 0;
  readonly YAML: 1;
  readonly TOML: 2;
};
export type QraceControlFormat = (typeof QraceControlFormat)[keyof typeof QraceControlFormat];

/**
 * The type of a module of a twin's cluster.
 */
export declare const QraceTwinModuleType: {
  readonly QCM: 0;
  readonly QCM_RF: 1;
  readonly QRM: 2;
  readonly QRM_RF: 3;
  readonly QTM: 4;
};
export type QraceTwinModuleType = (typeof QraceTwinModuleType)[keyof typeof QraceTwinModuleType];

/**
 * Where a drive's carrier goes by a positive phase shift.
 */
export declare const QraceTwinPhaseDirection: {
  /**
   * Behind, as the `Rz` of `qblox-scheduler` needs. It is the default.
   */
  readonly BEHIND: 0;
  /**
   * Ahead, as Qblox documents.
   */
  readonly AHEAD: 1;
};
export type QraceTwinPhaseDirection = (typeof QraceTwinPhaseDirection)[keyof typeof QraceTwinPhaseDirection];

/**
 * What a call came to. Anything but `QRACE_TWIN_OK` is a failure.
 */
export declare const QraceTwinStatus: {
  readonly OK: 0;
  /**
   * The caller passed a value that cannot be used: a chip, a wiring or an option the twin
   * refuses, or a null pointer.
   */
  readonly INVALID_INPUT: 1;
  /**
   * An instrument of the twin could not listen on a port.
   */
  readonly LISTEN_ERROR: 2;
  /**
   * A fault in the twin itself.
   */
  readonly INTERNAL_ERROR: 3;
};
export type QraceTwinStatus = (typeof QraceTwinStatus)[keyof typeof QraceTwinStatus];

/**
 * A running twin: its cluster and SPI racks, until `qrace_twin_stop`.
 */
export declare class QraceControlTwin extends QraceTwinHandle {
  private readonly type: 'QraceControlTwin';
}

/**
 * A chip, checked: each value in its range, and its names matching.
 */
export declare class QraceTwinChip extends QraceTwinHandle {
  private readonly type: 'QraceTwinChip';
}

/**
 * How the instruments are wired to a chip, checked as far as it can be without the chip and the
 * cluster, which starting a twin checks.
 */
export declare class QraceTwinWiring extends QraceTwinHandle {
  private readonly type: 'QraceTwinWiring';
}

/**
 * Where a twin's instruments listen, which a program connects to as to real instruments.
 */
export interface QraceTwinAddresses {
  /**
   * The cluster's, as `HOST:PORT`.
   */
  cluster?: string;
  /**
   * `rack_count` racks, in the order of their names.
   */
  racks: QraceTwinRack[];
  /**
   * `other_cluster_count` further clusters, in the order of their names.
   */
  otherClusters: QraceTwinClusterAddress[];
}

/**
 * A coupler's DC bias: an output of a module of an SPI rack.
 */
export interface QraceTwinBiasLine {
  coupler?: string;
  /**
   * The name of the rack.
   */
  component?: string;
  /**
   * The module's address in the rack, from 1 to 15.
   */
  module: number;
  /**
   * The output's index on the module.
   */
  dac: number;
  /**
   * The resistance, in ohms, that turns the voltage of a D5a into a current; null on an S4g.
   */
  resistance?: number;
}

/**
 * A chip: each array holds its count of values, and is null if that is 0. A number that may be
 * left out is null if it is.
 */
export interface QraceTwinChipValues {
  transmons: QraceTwinTransmon[];
  resonators: QraceTwinResonator[];
  couplers: QraceTwinCoupler[];
  /**
   * Whether two driven transmons pick up the static ZZ of the parked coupler between them;
   * true if null.
   */
  staticZz?: boolean;
  /**
   * What seeds the noise; fresh for each twin if null.
   */
  noiseSeed?: bigint;
  /**
   * How many bins a turn of a flux pulse's carrier phase is rounded to; exact if null.
   */
  fluxPhaseBins?: number;
}

/**
 * A further cluster of a twin of several. Zeros and nulls but for `name` are the defaults.
 */
export interface QraceTwinCluster {
  /**
   * The name the wiring gives it.
   */
  name?: string;
  /**
   * Its local port; 0 picks a free one.
   */
  port: number;
  /**
   * `module_count` modules, as those of `QraceTwinOptions`.
   */
  modules: QraceTwinModule[];
}

/**
 * Where a further cluster of a twin of several listens.
 */
export interface QraceTwinClusterAddress {
  name?: string;
  /**
   * `HOST:PORT`.
   */
  address?: string;
}

/**
 * An RF output or input of a module of a cluster, and the gain of the cable on it.
 */
export interface QraceTwinConnector {
  /**
   * The name of the cluster.
   */
  component?: string;
  /**
   * The module's slot, from 1.
   */
  slot: number;
  index: number;
  /**
   * In dB, attenuators and amplifiers together.
   */
  gain: number;
}

/**
 * A flux-tunable coupler, by its name. A number that may be left out is null if it is.
 */
export interface QraceTwinCoupler {
  name?: string;
  /**
   * The names of the transmons it couples.
   */
  transmons: (string | null)[];
  /**
   * Of its transition from |0> to |1> at zero flux, in Hz.
   */
  maxFrequency: number;
  /**
   * The part of its Josephson energy left at half a flux quantum, from 0 to 1.
   */
  asymmetry: number;
  /**
   * In Hz; below 0.
   */
  anharmonicity: number;
  /**
   * Its exchange coupling to each of its transmons, in their order, in Hz.
   */
  couplings: number[];
  /**
   * The exchange coupling between its transmons themselves, in Hz.
   */
  directCoupling: number;
  /**
   * Its relaxation time, in seconds; null if it does not decay.
   */
  t1?: number;
  /**
   * Its dephasing time, in seconds; given with `t1`.
   */
  t2?: number;
  /**
   * Its flux, in flux quanta, without a current or a pulse.
   */
  fluxOffset: number;
  /**
   * The flux, in flux quanta, of an ampere of DC current.
   */
  fluxPerCurrent: number;
  /**
   * The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip; not 0.
   */
  fluxPerAmplitude: number;
}

/**
 * What a transmon's drive line plays that also reaches another transmon.
 */
export interface QraceTwinCrosstalk {
  /**
   * The transmon whose drive line it is.
   */
  line?: string;
  /**
   * The transmon it also reaches.
   */
  transmon?: string;
  /**
   * Its amplitude at that transmon, against the line's at its own.
   */
  gain: number;
  /**
   * How far its carrier is ahead there of the line's at its own, in degrees.
   */
  phase: number;
}

/**
 * The drive line of a transmon.
 */
export interface QraceTwinDrive {
  transmon?: string;
  connector: QraceTwinConnector;
}

/**
 * A readout feedline: the resonators hanging on it, and where it meets the cluster.
 */
export interface QraceTwinFeedline {
  /**
   * The names of the `transmon_count` transmons whose resonators hang on it.
   */
  transmons: (string | null)[];
  /**
   * The output that drives it.
   */
  source: QraceTwinConnector;
  /**
   * The input it reaches.
   */
  sink: QraceTwinConnector;
  /**
   * The standard deviation of the I, and of the Q, averaged over a microsecond, in full-scale
   * units.
   */
  noise: number;
  /**
   * The time of flight from its output to its input, in ns.
   */
  delay: bigint;
}

/**
 * A coupler's flux line.
 */
export interface QraceTwinFluxLine {
  coupler?: string;
  port: QraceTwinConnector;
  /**
   * The frequency of the local oscillator that mixes an RF output down, in Hz; null for a
   * baseband output.
   */
  mixerFrequency?: number;
}

/**
 * A module of a twin's cluster, in a slot.
 */
export interface QraceTwinModule {
  slot: number;
  moduleType: QraceTwinModuleType;
}

/**
 * How a twin is started. Zeros and nulls are the defaults.
 */
export interface QraceTwinOptions {
  /**
   * The name the wiring gives the cluster; `cluster` if null.
   */
  cluster?: string;
  /**
   * The cluster's local port; 0 picks a free one.
   */
  port: number;
  /**
   * What the noise starts from, in place of the chip's `noise_seed`; the chip's if null.
   */
  seed?: bigint;
  /**
   * `module_count` modules, each in a slot the wiring would give another module. Each other
   * slot the wiring names gets the module it needs.
   */
  modules: QraceTwinModule[];
  /**
   * The answer to `*IDN?`; that of a cluster if null.
   */
  idn?: string;
  /**
   * `other_cluster_count` further clusters, besides `cluster`; none if 0.
   */
  otherClusters: QraceTwinCluster[];
}

/**
 * Where an SPI rack of a twin listens.
 */
export interface QraceTwinRack {
  name?: string;
  /**
   * `socket://HOST:PORT`.
   */
  address?: string;
}

/**
 * A transmon's readout resonator, by the name of its transmon.
 */
export interface QraceTwinResonator {
  name?: string;
  /**
   * Of its dip with its transmon in |0>, at a weak readout, in Hz.
   */
  frequency: number;
  /**
   * The shift of its dip, in Hz, with its transmon in |1>; not 0.
   */
  dispersiveShift: number;
  /**
   * Of its dip at a readout too strong for the transmon to shift it, in Hz.
   */
  bareFrequency: number;
  /**
   * The amplitude at the chip at which its dip is half way to its bare frequency.
   */
  criticalAmplitude: number;
  internalQuality: number;
  couplingQuality: number;
}

/**
 * A fixed-frequency transmon of a chip, by its name.
 */
export interface QraceTwinTransmon {
  name?: string;
  /**
   * Of the transition from |0> to |1>, in Hz.
   */
  frequency: number;
  /**
   * The frequency of |1> to |2> less that of |0> to |1>, in Hz; below 0.
   */
  anharmonicity: number;
  /**
   * The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip.
   */
  rabiFrequency: number;
  /**
   * The relaxation time, in seconds.
   */
  t1: number;
  /**
   * The dephasing time, in seconds: at most twice `t1`.
   */
  t2: number;
  phaseDirection: QraceTwinPhaseDirection;
  /**
   * The population of |1> that it relaxes to, as its bath excites it, from 0 up to 0.5.
   */
  residualPopulation: number;
  /**
   * How far its frequency wanders, in Hz over the square root of a second the chip plays.
   */
  frequencyDrift: number;
}

/**
 * A wiring: each array holds its count of values, and is null if that is 0.
 */
export interface QraceTwinWiringValues {
  drives: QraceTwinDrive[];
  feedlines: QraceTwinFeedline[];
  fluxes: QraceTwinFluxLine[];
  biases: QraceTwinBiasLine[];
  crosstalk: QraceTwinCrosstalk[];
  /**
   * The names of the clusters that SYNQ joins, which share their reference.
   */
  synq: (string | null)[];
}

/**
 * Writes the values of a chip to `*values`, every one of them set that it has. Its pointers are
 * valid until the chip is freed.
 */
export declare function chipGetValues(chip: QraceTwinChip | null): QraceTwinChipValues;

/**
 * Makes a chip of values, and checks it as `qrace_twin_chip_read` checks one it reads. A name given
 * twice is refused. The values are copied: they may be freed once it returns.
 *
 * On success `*chip` is a handle to free with `qrace_twin_chip_free`; on failure it is null.
 */
export declare function chipNew(values: QraceTwinChipValues): QraceTwinChip;

/**
 * Reads a chip from text of a format, and checks it: that it has the attributes of a chip and no
 * others, each of its type and in its range, and that its names match.
 *
 * On success `*chip` is a handle to free with `qrace_twin_chip_free`; on failure it is null.
 */
export declare function chipRead(text: string | null, format: QraceControlFormat): QraceTwinChip;

/**
 * Writes a chip to `*json`, every attribute of it set. Free it with `qrace_twin_free_string`.
 */
export declare function chipToJson(chip: QraceTwinChip | null): string | null;

/**
 * Writes the twin's addresses to `*addresses`. Its pointers are valid until the twin is stopped.
 */
export declare function getAddresses(twin: QraceControlTwin | null): QraceTwinAddresses;

/**
 * Writes the version of the library that is loaded to `*version`, as `2027.1.0-rc.6`. It may be
 * another than the one a program was compiled with. Free it with `qrace_twin_free_string`.
 */
export declare function getVersion(): string | null;

/**
 * Starts the digital twin of a chip, its wiring and its instruments, on free local ports, and
 * writes its handle to `*twin`, or null if it fails. The chip and the wiring are copied: they may
 * be freed once it returns.
 *
 * `options` is null for the defaults. A chip and a wiring that do not fit each other, or a module
 * that does not fit the wiring, are `QRACE_TWIN_INVALID_INPUT`.
 */
export declare function start(chip: QraceTwinChip | null, wiring: QraceTwinWiring | null, options: QraceTwinOptions | null): Promise<QraceControlTwin>;

/**
 * Writes the values of a wiring to `*values`. Its pointers are valid until the wiring is freed.
 */
export declare function wiringGetValues(wiring: QraceTwinWiring | null): QraceTwinWiringValues;

/**
 * Makes a wiring of values, and checks it as `qrace_twin_wiring_read` checks one it reads, as
 * `qrace_twin_chip_new` makes a chip. Free it with `qrace_twin_wiring_free`.
 */
export declare function wiringNew(values: QraceTwinWiringValues): QraceTwinWiring;

/**
 * Reads a wiring from text of a format, as `qrace_twin_chip_read` reads a chip. Its values are
 * checked as far as they can be without the chip and the cluster, which starting a twin checks.
 * Free it with `qrace_twin_wiring_free`.
 */
export declare function wiringRead(text: string | null, format: QraceControlFormat): QraceTwinWiring;

/**
 * Writes a wiring to `*json`. Free it with `qrace_twin_free_string`.
 */
export declare function wiringToJson(wiring: QraceTwinWiring | null): string | null;
