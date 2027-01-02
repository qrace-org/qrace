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

import type { QraceTunerSession, QraceTunerSessionConfig, QraceTunerTune } from '../generated/qrace_tuner/index.js';
import {
  checkHandle,
  checkInstance,
  checkOptions,
  checkPlainObject,
  checkText,
  checkTexts,
  describe,
  refuse,
} from './arguments.js';
import { DeviceConfig, DeviceState, HardwareConfig, Limits, NodeConfig, SpiConfig } from './documents.js';
import type { TunerError } from './errors.js';
import { native } from './native.js';
import { type NodeRun, takeRun } from './run.js';

/** The names `SessionOptions` has. */
const OPTION_NAMES = [
  'qubits',
  'deviceConfig',
  'hardwareConfig',
  'clusters',
  'nodeConfig',
  'couplers',
  'spiConfig',
  'spiPort',
  'start',
  'output',
  'timeout',
  'dependsOn',
  'limits',
];
const DEFAULT_TIMEOUT = 60;
/** What 32 bits count in milliseconds: 49 days. */
const MAX_TIMEOUT = (2 ** 32 - 1) / 1000;

/** What a session is opened with. */
export interface SessionOptions {
  /** The qubits to tune. The device file numbers them from 0 in this order. */
  qubits: readonly string[];
  deviceConfig: DeviceConfig;
  hardwareConfig: HardwareConfig;
  /** The address of each cluster, by its name in the hardware configuration. */
  clusters: Readonly<Record<string, string>>;
  /** How each node is run, where its defaults do not do. */
  nodeConfig?: NodeConfig;
  /** The couplers to tune, each of two of the qubits. They need `spiConfig` and `spiPort`. */
  couplers?: readonly string[];
  spiConfig?: SpiConfig;
  /** The port of the SPI rack: a serial port, or `socket://HOST:PORT`. */
  spiPort?: string;
  /** What an earlier session found, to start from. */
  start?: DeviceState;
  /** The folder to write what is measured and found to. Nothing is written without one. */
  output?: string;
  /** How long a cluster may take to answer, and to run a program beyond how long it plays, in seconds: 60. */
  timeout?: number;
  /** The nodes that each node named here runs after, in place of its own. */
  dependsOn?: Readonly<Record<string, readonly string[]>>;
  /** How far the session may go. Nothing is held back without them. */
  limits?: Limits;
}

/** A node of a tune that starts, or that has run. */
export interface Progress {
  readonly node: string;
  /** The qubits or couplers it runs for. */
  readonly elements: string[];
  /** What it measured and found, once it has run. Left out as it starts. */
  readonly run?: NodeRun;
}

/** Is told of each node of a tune, which waits for the promise it may give. */
export type OnProgress = (progress: Progress) => void | Promise<void>;

/**
 * A calibration session: what is known of the chip, and the connections to its instruments. Those are closed by
 * `close`, or at the end of the block it is declared in with `using`.
 *
 * A call waits for the one before it. While a tune runs, any other than `stop` and `close` is refused. `close` stops a
 * tune; the other calls made before it are done, and those made after it are refused.
 */
export class Session implements Disposable {
  readonly #handle: QraceTunerSession;
  /** How often a stop was asked for. The library does not know of a tune yet while another thread starts it. */
  #stopCount = 0;
  #isClosed = false;
  /** The calls that use the handle, which is freed once there are none. */
  #callCount = 0;
  /** The tunes that have started and are not over. */
  #tuneCount = 0;

  private constructor(handle: QraceTunerSession) {
    this.#handle = checkHandle(handle, native.QraceTunerSession, 'Session', 'Session.open');
  }

  /** Connects to each cluster, and to the SPI rack if there are couplers. */
  static async open(options: SessionOptions): Promise<Session> {
    using config = makeConfig(options);
    return new Session(await native.open(config));
  }

  /**
   * Runs `target` and the nodes it depends on, for each qubit or coupler that is not calibrated for them yet, and gives
   * the run of each node that ran, in order. `onProgress` is told as each node starts and as it ends. What it throws
   * stops the tune, and rejects its promise once the node in hand has run: a node is in hand once its start is told.
   */
  async tune(target: string, onProgress?: OnProgress): Promise<NodeRun[]> {
    checkText(target, 'target');
    checkOnProgress(onProgress);
    return await this.#goThrough((session) => native.startTune(session, target), onProgress);
  }

  /**
   * Runs nodes in the order given, for every qubit or coupler, whatever they depend on. One that fails a node is not
   * run for the nodes after it. The rest is as `tune`.
   */
  async runNodes(nodes: readonly string[], onProgress?: OnProgress): Promise<NodeRun[]> {
    const names = checkTexts(nodes, 'nodes');
    checkOnProgress(onProgress);
    return await this.#goThrough((session) => native.startNodes(session, names), onProgress);
  }

  /** Runs one node for every qubit, or every coupler, calibrated or not. */
  async runNode(node: string): Promise<NodeRun> {
    checkText(node, 'node');
    return takeRun(await this.#call((session) => native.runNode(session, node)));
  }

  /**
   * Asks a tune to stop before its next node, and a node of couplers, of a tune or of `runNode`, before its next
   * current. The promise of the call that runs it is then rejected with an error of the kind `'stopped'`. While nothing
   * runs, it does nothing.
   */
  stop(): void {
    native.stop(this.#openHandle);
    this.#stopCount++;
  }

  /** What is known of the chip, which a later session may start from. */
  async getDeviceState(): Promise<DeviceState> {
    return DeviceState.fromHandle(await this.#call((session) => native.getDeviceState(session)));
  }

  /**
   * The chip as calibrated, as OpenPulse: a program that includes it as `device.inc` runs the calibrated gates through
   * qrace-control.
   */
  async getDeviceFile(): Promise<string> {
    return (await this.#call((session) => native.getDeviceFile(session)))!;
  }

  /**
   * Closes the connections, once the calls made before it are done. A tune is stopped, as by `stop`, and they close as
   * it ends. Closing twice does nothing.
   */
  close(): void {
    if (this.#isClosed) {
      return;
    }
    // A stop would stop a node of `runNode` too.
    if (this.#tuneCount > 0) {
      native.stop(this.#handle);
    }
    this.#stopCount++;
    this.#isClosed = true;
    this.#freeOnceUnused();
  }

  [Symbol.dispose](): void {
    this.close();
  }

  get #openHandle(): QraceTunerSession {
    if (this.#isClosed) {
      throw getClosedError();
    }
    return this.#handle;
  }

  /** Makes a call that takes long, which a session that is closed meanwhile waits for. */
  async #call<T>(call: (session: QraceTunerSession) => Promise<T>): Promise<T> {
    const session = this.#openHandle;
    this.#callCount++;
    try {
      return await call(session);
    } finally {
      this.#callCount--;
      this.#freeOnceUnused();
    }
  }

  /** Starts a tune and goes through it. One that was asked to stop while it started is stopped at once. */
  async #goThrough(
    start: (session: QraceTunerSession) => Promise<QraceTunerTune>,
    onProgress?: OnProgress,
  ): Promise<NodeRun[]> {
    const stopCount = this.#stopCount;
    using tune = await this.#call(start);
    this.#tuneCount++;
    try {
      // A handle that was freed meanwhile has stopped the tune.
      if (this.#stopCount > stopCount && !this.#handle.isClosed) {
        native.stop(this.#handle);
      }
      return await goThrough(tune, onProgress);
    } finally {
      this.#tuneCount--;
    }
  }

  #freeOnceUnused(): void {
    if (this.#isClosed && this.#callCount === 0) {
      this.#handle.close();
    }
  }
}

/** The options as the library takes them. */
function makeConfig(options: SessionOptions): QraceTunerSessionConfig {
  checkOptions(options, 'options', OPTION_NAMES);
  const config = native.sessionConfigNew(
    checkTexts(options.qubits, 'qubits'),
    checkInstance(options.deviceConfig, DeviceConfig, 'deviceConfig').handle,
    checkInstance(options.hardwareConfig, HardwareConfig, 'hardwareConfig').handle,
  );
  for (const [name, address] of Object.entries(checkPlainObject(options.clusters, 'clusters'))) {
    const checkedAddress = checkText(address, `the address of '${name}'`);
    native.sessionConfigAddCluster(config, checkText(name, 'the name of a cluster'), checkedAddress);
  }
  native.sessionConfigSetTimeout(config, toMilliseconds(options.timeout));
  setCouplers(config, options);
  setNodes(config, options);
  if (options.start !== undefined) {
    native.sessionConfigSetStart(config, checkInstance(options.start, DeviceState, 'start').handle);
  }
  if (options.output !== undefined) {
    native.sessionConfigSetOutput(config, checkText(options.output, 'output'));
  }
  if (options.limits !== undefined) {
    native.sessionConfigSetLimits(config, checkInstance(options.limits, Limits, 'limits').handle);
  }
  return config;
}

function setCouplers(config: QraceTunerSessionConfig, options: SessionOptions): void {
  const { couplers = [], spiConfig, spiPort } = options;
  native.sessionConfigSetCouplers(config, checkTexts(couplers, 'couplers'));
  if ((spiConfig === undefined) !== (spiPort === undefined)) {
    throw refuse('spiConfig needs the spiPort of its rack, and spiPort its spiConfig');
  }
  if (spiConfig !== undefined) {
    const { handle } = checkInstance(spiConfig, SpiConfig, 'spiConfig');
    native.sessionConfigSetSpi(config, handle, checkText(spiPort, 'spiPort'));
  }
}

function setNodes(config: QraceTunerSessionConfig, options: SessionOptions): void {
  const { nodeConfig, dependsOn = {} } = options;
  if (nodeConfig !== undefined) {
    native.sessionConfigSetNodeConfig(config, checkInstance(nodeConfig, NodeConfig, 'nodeConfig').handle);
  }
  for (const [node, nodes] of Object.entries(checkPlainObject(dependsOn, 'dependsOn'))) {
    const names = checkTexts(nodes, `dependsOn['${node}']`);
    native.sessionConfigAddDependency(config, checkText(node, 'a node of dependsOn'), names);
  }
}

function toMilliseconds(timeout: unknown = DEFAULT_TIMEOUT): bigint {
  if (typeof timeout !== 'number' || !(timeout > 0 && timeout <= MAX_TIMEOUT)) {
    const wanted = `a number of seconds above 0, and at most ${MAX_TIMEOUT}`;
    throw refuse(`timeout must be ${wanted}, not ${describe(timeout)}`);
  }
  // A timeout of less than a millisecond is one, as 0 would be none.
  return BigInt(Math.ceil(timeout * 1000));
}

function checkOnProgress(onProgress: unknown): void {
  if (onProgress !== undefined && typeof onProgress !== 'function') {
    throw refuse(`onProgress must be a function, not ${describe(onProgress)}`);
  }
}

/** Goes through a tune, which is over once the promise is settled, and gives the run of each node that ran. */
async function goThrough(tune: QraceTunerTune, onProgress?: OnProgress): Promise<NodeRun[]> {
  const runs: NodeRun[] = [];
  try {
    while (await native.tuneAdvance(tune)) {
      const progress = takeProgress(tune);
      if (progress.run) {
        runs.push(progress.run);
      }
      await onProgress?.(progress);
    }
  } finally {
    await native.tuneEnd(tune);
  }
  return runs;
}

/** Copies the event a tune is at out of the library. */
function takeProgress(tune: QraceTunerTune): Progress {
  const event = native.tuneGetEvent(tune);
  const started = { node: event.node!, elements: event.elements.map((element) => element!) };
  if (event.kind === native.QraceTunerEventKind.STARTED) {
    return started;
  }
  return { ...started, run: takeRun(native.tuneGetRun(tune)) };
}

function getClosedError(): TunerError {
  return refuse('the session is closed');
}
