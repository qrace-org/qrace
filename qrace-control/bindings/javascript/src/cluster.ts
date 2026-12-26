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

import type { RfqQbloxCluster } from '../generated/rfqontrol/index.js';
import {
  checkHandle,
  checkInstance,
  checkNumber,
  checkOptions,
  checkText,
  refuse,
} from './arguments.js';
import { ClusterInstructions } from './documents.js';
import { native } from './native.js';
import { type Results, readResults } from './results.js';

/** The names `ConnectOptions` has. */
const CLOSED = 'the cluster is closed';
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
}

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
  readonly #handle: RfqQbloxCluster;
  /** Fulfilled once every call made so far has ended. */
  #lastCall: Promise<unknown> = Promise.resolve();

  private constructor(handle: RfqQbloxCluster) {
    this.#handle = checkHandle(handle, native.RfqQbloxCluster, 'Cluster', 'Cluster.connect');
  }

  /** Connects to the cluster at an address: `'192.168.0.2'`, or with a port, `'localhost:5025'`. */
  static async connect(address: string, options: ConnectOptions = {}): Promise<Cluster> {
    checkText(address, 'address');
    checkOptions(options, 'options', OPTION_NAMES);
    return new Cluster(await native.qbloxConnect(address, toMilliseconds(options.timeout)));
  }

  /** What the cluster says it is. */
  async getIdentity(): Promise<Identity> {
    const identity = await this.#enqueue(() => native.qbloxGetIdentity(this.#openHandle));
    const { manufacturer, model, serial, firmwareVersion } = identity;
    return {
      manufacturer: manufacturer!,
      model: model!,
      ...(serial !== undefined && { serial }),
      ...(firmwareVersion !== undefined && { firmwareVersion }),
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
   * `timeout` seconds, 10 if left out, or that stopped on an error is an `RfqontrolError`.
   */
  async waitDone(instructions: ClusterInstructions, timeout?: number): Promise<void> {
    const handle = getHandle(instructions);
    const milliseconds = toMilliseconds(timeout);
    await this.#enqueue(() => native.qbloxWaitDone(this.#openHandle, handle, milliseconds));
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

  /** Closes the connection. Closing it twice does nothing. */
  close(): void {
    this.#handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
  }

  get #openHandle(): RfqQbloxCluster {
    if (this.#handle.isClosed) {
      throw refuse(CLOSED);
    }
    return this.#handle;
  }

  /** Makes a call once those before it have ended, whether or not they failed. */
  #enqueue<T>(call: () => Promise<T>): Promise<T> {
    const result = this.#lastCall.then(call).catch((error: unknown) => {
      // One closed after the call was made, but before the library began it, is refused by the library.
      throw this.#handle.isClosed ? refuse(CLOSED) : error;
    });
    this.#lastCall = result.catch(() => {});
    return result;
  }
}

function getHandle(instructions: ClusterInstructions) {
  return checkInstance(instructions, ClusterInstructions, 'instructions').handle;
}

function toMilliseconds(timeout: number = DEFAULT_TIMEOUT): number {
  const seconds = checkNumber(timeout, 'timeout');
  if (!(seconds > 0 && seconds <= MAX_TIMEOUT)) {
    throw refuse(`timeout must be above 0 and at most ${MAX_TIMEOUT} seconds, not ${seconds}`);
  }
  // A timeout of less than a millisecond is one, as 0 would be none.
  return Math.ceil(seconds * 1000);
}
