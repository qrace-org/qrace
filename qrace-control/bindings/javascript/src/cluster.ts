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

import type {
  QraceControlChannelMap,
  QraceControlModuleParameter,
  QraceControlQbloxCluster,
  QraceControlRunControl,
} from '../generated/qrace_control/index.js';
import {
  checkHandle,
  checkInstance,
  checkList,
  checkNumber,
  checkOptions,
  checkPlainObject,
  checkText,
  findNumber,
  refuse,
  toRefusal,
} from './arguments.js';
import { ClusterInstructions } from './documents.js';
import { native } from './native.js';
import { type Results, readResults } from './results.js';
import {
  type Acquisition,
  readAcquisitions,
  readStatus,
  Sequence,
  type SequencerStatus,
} from './sequence.js';

const CLOSED = 'the cluster is closed';
/** The settings of a module that are one number: the C ABI has the numbers from 1 for them. */
const MODULE_PARAMETERS = [
  'output_attenuation',
  'input_attenuation',
  'input_gain',
  'dac_offset',
  'output_amplifier_offset',
  'input_offset',
  'lo_frequency',
  'lo_enabled',
] as const;
/** The names `ConnectOptions` has. */
const OPTION_NAMES = ['timeout'];
const DEFAULT_TIMEOUT = 10;
/** The library counts milliseconds in 32 bits: 49 days. */
const MAX_TIMEOUT = (2 ** 32 - 1) / 1000;

/** How a cluster is connected to. */
export interface ConnectOptions {
  /** How long to wait for the connection, and for each answer after it, in seconds: 10. */
  timeout?: number;
}

/** What a cluster says it is. */
export interface Identity {
  readonly manufacturer: string;
  readonly model: string;
  /** Left out if the cluster does not say. */
  readonly serial?: string;
  readonly firmwareVersion?: string;
  /** The version of the SCPI command set its firmware speaks. */
  readonly scpiVersion: { readonly major: number; readonly minor: number };
}

/**
 * A setting of a module that is one number: an attenuation or a gain in dB, an offset in volts,
 * the frequency of a local oscillator in Hz, or whether it is on, as 1 or 0.
 */
export type ModuleParameter = (typeof MODULE_PARAMETERS)[number];

/** The outputs or inputs each path of a sequencer is connected to: those of path 0, then of path 1. */
export type ChannelMap = readonly [readonly number[], readonly number[]];

/** A module in a slot of a cluster. */
export interface Module {
  readonly slot: number;
  readonly model: string;
  readonly isRf: boolean;
}

/**
 * A connection to a Qblox cluster. Its calls are done one after the other, in the order they are
 * made, and a `run` is one of them. It is closed by `close`, or at the end of the block it is
 * declared in with `using`.
 */
export class Cluster implements Disposable {
  readonly #handle: QraceControlQbloxCluster;
  readonly #runControl: QraceControlRunControl;
  /** Fulfilled once every call made so far has ended. */
  #lastCall: Promise<unknown> = Promise.resolve();

  private constructor(handle: QraceControlQbloxCluster, runControl: QraceControlRunControl) {
    this.#handle = checkHandle(handle, native.QraceControlQbloxCluster, 'Cluster', 'Cluster.connect');
    this.#runControl = runControl;
  }

  /** Connects to the cluster at an address: `'192.168.0.2'`, or with a port, `'localhost:5025'`. */
  static async connect(address: string, options: ConnectOptions = {}): Promise<Cluster> {
    checkText(address, 'address');
    checkOptions(options, 'options', OPTION_NAMES);
    const handle = await native.qbloxConnect(address, toMilliseconds(options.timeout));
    return new Cluster(handle, await native.qbloxGetRunControl(handle));
  }

  /** What the cluster says it is. */
  async getIdentity(): Promise<Identity> {
    const identity = await this.#enqueue(() => native.qbloxGetIdentity(this.#openHandle));
    const { manufacturer, model, serial, firmwareVersion, scpiMajor, scpiMinor } = identity;
    return {
      manufacturer: manufacturer!,
      model: model!,
      ...(serial !== undefined && { serial }),
      ...(firmwareVersion !== undefined && { firmwareVersion }),
      scpiVersion: { major: scpiMajor, minor: scpiMinor },
    };
  }

  /** The modules of the cluster, by slot. */
  async getModules(): Promise<Map<number, Module>> {
    return this.#enqueue(async () => {
      const modules = new Map<number, Module>();
      const count = await native.qbloxGetModuleCount(this.#openHandle);
      for (let index = 0; index < count; index++) {
        const { slot, model, isRf } = await native.qbloxGetModule(this.#openHandle, index);
        modules.set(slot, { slot, model: model!, isRf });
      }
      return modules;
    });
  }

  /** Sets the cluster up to run instructions: its settings, programs and waveforms. */
  async prepare(instructions: ClusterInstructions): Promise<void> {
    const handle = getHandle(instructions);
    await this.#enqueue(() => native.qbloxPrepare(this.#openHandle, handle));
  }

  /** Starts instructions the cluster is prepared for, all its sequencers together. */
  async start(instructions: ClusterInstructions): Promise<void> {
    const handle = getHandle(instructions);
    await this.#enqueue(() => native.qbloxStart(this.#openHandle, handle));
  }

  /**
   * Waits until every sequencer of the instructions has stopped. One that still runs after
   * `timeout` seconds, 10 if left out, or that stopped on an error is a `ControlError`.
   */
  async waitDone(instructions: ClusterInstructions, timeout?: number): Promise<void> {
    const handle = getHandle(instructions);
    const milliseconds = toMilliseconds(timeout);
    await this.#enqueue(() => native.qbloxWaitDone(this.#openHandle, handle, milliseconds));
  }

  /**
   * Stops the run that is waited for: every sequencer of the cluster stops, and the call that waits is a
   * `ControlError` of the kind `'stopped'`. It does not wait for the calls before it, and the next run is not
   * stopped.
   */
  stopRun(): void {
    native.runControlStop(this.#runControl);
  }

  /** What a run of the instructions measured, once it is done. */
  async getResults(instructions: ClusterInstructions): Promise<Results> {
    const handle = getHandle(instructions);
    using results = await this.#enqueue(() => native.qbloxGetResults(this.#openHandle, handle));
    return readResults(results);
  }

  /**
   * Runs instructions from their start to their results: the four steps above, with no other call
   * between them. `timeout` is that of `waitDone`.
   */
  async run(instructions: ClusterInstructions, timeout?: number): Promise<Results> {
    const handle = getHandle(instructions);
    const milliseconds = toMilliseconds(timeout);
    using results = await this.#enqueue(async () => {
      await native.qbloxPrepare(this.#openHandle, handle);
      await native.qbloxStart(this.#openHandle, handle);
      await native.qbloxWaitDone(this.#openHandle, handle, milliseconds);
      return native.qbloxGetResults(this.#openHandle, handle);
    });
    return readResults(results);
  }

  /**
   * Arms the sequencers of prepared instructions, to be started by `startAllSequencers`: with
   * those of other clusters, each is armed before any is started.
   */
  async arm(instructions: ClusterInstructions): Promise<void> {
    const handle = getHandle(instructions);
    await this.#call((cluster) => native.qbloxArm(cluster, handle));
  }

  /** Empties the error queue of the cluster, and fails if it held anything. */
  checkErrorQueue(): Promise<void> {
    return this.#call((cluster) => native.qbloxCheckErrorQueue(cluster));
  }

  /** Replaces the sequence of a sequencer. */
  async uploadSequence(slot: number, sequencer: number, sequence: Sequence): Promise<void> {
    const { handle } = checkInstance(sequence, Sequence, 'sequence');
    return this.#call((cluster) => native.qbloxUploadSequence(cluster, slot, sequencer, handle));
  }

  /** Readies a sequencer to start. What it acquired before is kept. */
  armSequencer(slot: number, sequencer: number): Promise<void> {
    return this.#call((cluster) => native.qbloxArmSequencer(cluster, slot, sequencer));
  }

  /** Starts an armed sequencer. */
  startSequencer(slot: number, sequencer: number): Promise<void> {
    return this.#call((cluster) => native.qbloxStartSequencer(cluster, slot, sequencer));
  }

  stopSequencer(slot: number, sequencer: number): Promise<void> {
    return this.#call((cluster) => native.qbloxStopSequencer(cluster, slot, sequencer));
  }

  /** Starts every armed sequencer of every module together. */
  startAllSequencers(): Promise<void> {
    return this.#call((cluster) => native.qbloxStartAllSequencers(cluster));
  }

  /** Stops every sequencer of every module, armed ones included. */
  stopAllSequencers(): Promise<void> {
    return this.#call((cluster) => native.qbloxStopAllSequencers(cluster));
  }

  /** Clears what a sequencer acquired, keeping its acquisitions. */
  deleteAcquisitionData(slot: number, sequencer: number): Promise<void> {
    return this.#call((cluster) => native.qbloxDeleteAcquisitionData(cluster, slot, sequencer));
  }

  /** Moves the trace the module's scope recorded into an acquisition of a sequencer. */
  storeScopeAcquisition(slot: number, sequencer: number, name: string): Promise<void> {
    return this.#call((cluster) =>
      native.qbloxStoreScopeAcquisition(cluster, slot, sequencer, name),
    );
  }

  async getSequencerStatus(slot: number, sequencer: number): Promise<SequencerStatus> {
    using report = await this.#call((cluster) =>
      native.qbloxGetSequencerStatus(cluster, slot, sequencer),
    );
    return readStatus(report);
  }

  /**
   * Waits until a sequencer is no longer running, and gives its status then. One that still runs
   * after `timeout` seconds, 10 if left out, is a `ControlError` of the kind `'timeout'`.
   */
  async waitForSequencer(
    slot: number,
    sequencer: number,
    timeout?: number,
  ): Promise<SequencerStatus> {
    const milliseconds = toMilliseconds(timeout);
    using report = await this.#call((cluster) =>
      native.qbloxWaitForSequencer(cluster, slot, sequencer, milliseconds),
    );
    return readStatus(report);
  }

  /** Everything a sequencer acquired, by the name of the acquisition. */
  async getAcquisitions(slot: number, sequencer: number): Promise<Map<string, Acquisition>> {
    using acquisitions = await this.#call((cluster) =>
      native.qbloxGetAcquisitions(cluster, slot, sequencer),
    );
    return readAcquisitions(acquisitions);
  }

  /** Takes the 10 MHz reference from the cluster's own clock, or from its reference input. */
  setReferenceSource(isInternal: boolean): Promise<void> {
    return this.#call((cluster) => native.qbloxSetReferenceSource(cluster, isInternal));
  }

  /** Sets a setting of a module. `index` says which output, input or oscillator of the module. */
  async setModuleParameter(
    slot: number,
    parameter: ModuleParameter,
    index: number,
    value: number,
  ): Promise<void> {
    const number = findParameter(parameter);
    return this.#call((cluster) =>
      native.qbloxSetModuleParameter(cluster, slot, number, index, value),
    );
  }

  async getModuleParameter(slot: number, parameter: ModuleParameter, index: number): Promise<number> {
    const number = findParameter(parameter);
    return this.#call((cluster) => native.qbloxGetModuleParameter(cluster, slot, number, index));
  }

  /** The whole configuration of a sequencer, as the cluster keeps it: its own JSON. */
  async getSequencerConfig(slot: number, sequencer: number): Promise<Record<string, unknown>> {
    return JSON.parse(
      (await this.#call((cluster) => native.qbloxGetSequencerConfig(cluster, slot, sequencer)))!,
    );
  }

  /**
   * Sets some values of the configuration of a sequencer and leaves the rest as it is. Each name
   * of `changes` is a JSON pointer into the configuration, such as `'/awg/0/nco/freq_hz'`.
   */
  async updateSequencerConfig(
    slot: number,
    sequencer: number,
    changes: Readonly<Record<string, unknown>>,
  ): Promise<void> {
    const json = JSON.stringify(checkPlainObject(changes, 'changes'));
    return this.#call((cluster) =>
      native.qbloxUpdateSequencerConfig(cluster, slot, sequencer, json),
    );
  }

  /** The outputs the paths of a sequencer are connected to. */
  async getChannelMap(slot: number, sequencer: number): Promise<ChannelMap> {
    using channels = await this.#call((cluster) =>
      native.qbloxGetChannelMap(cluster, slot, sequencer),
    );
    return readChannelMap(native.channelsGet(channels));
  }

  /** Connects the paths of a sequencer to the outputs of its module; `[[], []]` disconnects it. */
  async setChannelMap(slot: number, sequencer: number, map: ChannelMap): Promise<void> {
    const channels = writeChannelMap(map);
    return this.#call((cluster) => native.qbloxSetChannelMap(cluster, slot, sequencer, channels));
  }

  /** The inputs the acquisition paths of a sequencer are connected to. Readout modules only. */
  async getAcquisitionChannelMap(slot: number, sequencer: number): Promise<ChannelMap> {
    using channels = await this.#call((cluster) =>
      native.qbloxGetAcquisitionChannelMap(cluster, slot, sequencer),
    );
    return readChannelMap(native.channelsGet(channels));
  }

  /** Connects the acquisition paths of a sequencer to the inputs of its module. */
  async setAcquisitionChannelMap(slot: number, sequencer: number, map: ChannelMap): Promise<void> {
    const channels = writeChannelMap(map);
    return this.#call((cluster) =>
      native.qbloxSetAcquisitionChannelMap(cluster, slot, sequencer, channels),
    );
  }

  /** The configuration of the scope of a readout module, which records raw input: its own JSON. */
  async getScopeConfig(slot: number): Promise<Record<string, unknown>> {
    return JSON.parse((await this.#call((cluster) => native.qbloxGetScopeConfig(cluster, slot)))!);
  }

  /** Sets some values of the configuration of a scope, as `updateSequencerConfig` does. */
  async updateScopeConfig(slot: number, changes: Readonly<Record<string, unknown>>): Promise<void> {
    const json = JSON.stringify(checkPlainObject(changes, 'changes'));
    return this.#call((cluster) => native.qbloxUpdateScopeConfig(cluster, slot, json));
  }

  /** The configuration of a channel of a QTM: its own JSON. */
  async getIoChannelConfig(slot: number, channel: number): Promise<Record<string, unknown>> {
    return JSON.parse(
      (await this.#call((cluster) => native.qbloxGetIoChannelConfig(cluster, slot, channel)))!,
    );
  }

  /**
   * Sets some values of the configuration of a channel of a QTM and leaves the rest as it is.
   * Each name of `changes` is the name of a value, such as `'out_mode'`.
   */
  async updateIoChannelConfig(
    slot: number,
    channel: number,
    changes: Readonly<Record<string, unknown>>,
  ): Promise<void> {
    const json = JSON.stringify(checkPlainObject(changes, 'changes'));
    return this.#call((cluster) =>
      native.qbloxUpdateIoChannelConfig(cluster, slot, channel, json),
    );
  }

  /** What the scope of a channel of a QTM recorded since it was last read. */
  async getIoChannelScopeData(slot: number, channel: number): Promise<unknown[]> {
    return JSON.parse(
      (await this.#call((cluster) => native.qbloxGetIoChannelScopeData(cluster, slot, channel)))!,
    );
  }

  /** Closes the connection. Closing it twice does nothing. */
  close(): void {
    this.#handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
  }

  get #openHandle(): QraceControlQbloxCluster {
    if (this.#handle.isClosed) {
      throw refuse(CLOSED);
    }
    return this.#handle;
  }

  /** Makes one call of the library on the cluster, in its turn. */
  #call<T>(call: (cluster: QraceControlQbloxCluster) => Promise<T>): Promise<T> {
    return this.#enqueue(() => call(this.#openHandle));
  }

  /** Makes a call once those before it have ended, whether or not they failed. */
  #enqueue<T>(call: () => Promise<T>): Promise<T> {
    const result = this.#lastCall.then(call).catch((error: unknown) => {
      // One closed after the call was made, but before the library began it, is refused by the library.
      throw this.#handle.isClosed ? refuse(CLOSED) : toRefusal(error);
    });
    this.#lastCall = result.catch(() => {});
    return result;
  }
}

function getHandle(instructions: ClusterInstructions) {
  return checkInstance(instructions, ClusterInstructions, 'instructions').handle;
}

function findParameter(parameter: ModuleParameter): QraceControlModuleParameter {
  return findNumber(MODULE_PARAMETERS, parameter, 'a setting of a module', 1);
}

function readChannelMap(channels: QraceControlChannelMap): ChannelMap {
  return [channels.path0, channels.path1];
}

function writeChannelMap(map: ChannelMap): QraceControlChannelMap {
  const paths = checkList(map, 'a channel map');
  if (paths.length !== 2) {
    throw refuse(`a channel map has the channels of two paths, not of ${paths.length}`);
  }
  return { path0: [...map[0]], path1: [...map[1]] };
}

/**
 * A time in seconds as the whole milliseconds the C ABI counts: 10 seconds if left out.
 *
 * @internal
 */
export function toMilliseconds(timeout: number = DEFAULT_TIMEOUT): number {
  const seconds = checkNumber(timeout, 'timeout');
  if (!(seconds > 0 && seconds <= MAX_TIMEOUT)) {
    throw refuse(`timeout must be above 0 and at most ${MAX_TIMEOUT} seconds, not ${seconds}`);
  }
  // A timeout of less than a millisecond is one, as 0 would be none.
  return Math.ceil(seconds * 1000);
}
