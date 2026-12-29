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

/** Sends circuits to quantum computers, as jobs, and reads what they measured. */

import { setTimeout as sleep } from 'node:timers/promises';

import type {
  QraceBackend,
  QraceBackendInfo,
  QraceCircuits,
  QraceJob,
  QraceJobResult,
  QraceJobStatus,
  QraceProvider,
  QraceRunOptions,
} from '../generated/qrace/index.js';
import {
  checkBigCount,
  checkCount,
  checkHandle,
  checkInstance,
  checkList,
  checkNumber,
  checkOpen,
  checkOptions,
  checkText,
  describe,
  refuse,
} from './arguments.js';
import { QuantumCircuit } from './circuit.js';
import { type Counts, readCounts } from './counts.js';
import { native } from './native.js';
import { Target } from './transpile.js';

/** How long a wait sleeps before it asks again: longer each time, up to the longest. */
const FIRST_PAUSE_MS = 100;
const LONGEST_PAUSE_MS = 2000;
/** The status of each number the C ABI has for one. */
const JOB_STATUSES: Record<QraceJobStatus, JobStatus> = {
  0: 'queued',
  1: 'running',
  2: 'done',
  3: 'cancelled',
  4: 'failed',
};
/** The statuses that nothing more happens after. */
const FINAL_STATUSES: readonly JobStatus[] = ['done', 'cancelled', 'failed'];

/** How far a job is. A queued one waits for its turn, and what a done one measured can be read. */
export type JobStatus = 'queued' | 'running' | 'done' | 'cancelled' | 'failed';

/** Whether nothing more happens to a job of this status. */
export function isFinalStatus(status: JobStatus): boolean {
  return FINAL_STATUSES.includes(status);
}

/** How circuits are run. */
export interface RunOptions {
  /** How many times each circuit is run: 1024 if left out. */
  shots?: number | bigint;
}

/** What cuts a wait short. */
export interface ResultOptions {
  /** Rejects the wait with its reason once it is aborted. The job itself goes on. */
  signal?: AbortSignal;
}

/** How long a job is waited for. */
export interface WaitOptions extends ResultOptions {
  /** The most seconds to wait: as long as the job takes if left out. */
  timeout?: number;
}

/** A server that knows some quantum computers. */
export class Provider {
  readonly #handle: QraceProvider;

  /**
   * The server at `url`, on the internet, on a network or on this computer. `token` is the app
   * token of an account on it; a server without accounts needs none. Nothing is sent yet.
   */
  constructor(url: string, token?: string);
  /** @internal */
  constructor(handle: QraceProvider);
  constructor(urlOrHandle: string | QraceProvider, token?: string) {
    if (urlOrHandle instanceof native.QraceProvider) {
      this.#handle = urlOrHandle;
      return;
    }
    this.#handle = native.providerNew(
      checkText(urlOrHandle, 'url'),
      token === undefined ? null : checkText(token, 'token'),
    );
  }

  /**
   * The backend at `url` itself, with no frontend in between. Its admin registered this program's
   * public key under the name `client`. `keyFile` is the PEM file of the private key, which signs
   * each request and is never sent. Nothing is sent yet.
   */
  static withKey(url: string, client: string, keyFile: string): Provider {
    return new Provider(
      native.providerNewWithKey(
        checkText(url, 'url'),
        checkText(client, 'client'),
        checkText(keyFile, 'keyFile'),
      ),
    );
  }

  /** The same backend for one of the client's own users, whose jobs no other user sees. */
  forUser(user: string): Provider {
    return new Provider(native.providerGetForUser(this.#openHandle, checkText(user, 'user')));
  }

  /** Asks the server for the quantum computers it knows, those that are offline too. */
  async backends(): Promise<Backend[]> {
    using list = await native.providerGetBackends(this.#openHandle);
    const backends: Backend[] = [];
    const count = native.backendsGetCount(list);
    for (let index = 0; index < count; index++) {
      backends.push(Backend.fromHandle(native.backendsGetBackend(list, index)));
    }
    return backends;
  }

  /** Asks the server for the quantum computer of a name. */
  async getBackend(name: string): Promise<Backend> {
    const checkedName = checkText(name, 'name');
    return Backend.fromHandle(await native.providerGetBackend(this.#openHandle, checkedName));
  }

  /** Asks the server for a job that was sent before, from this program or another. */
  async job(jobId: string): Promise<Job> {
    const checkedId = checkText(jobId, 'jobId');
    return Job.fromHandle(await native.providerGetJob(this.#openHandle, checkedId));
  }

  /** Gives the memory of the provider back now. */
  close(): void {
    this.#handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
  }

  get #openHandle(): QraceProvider {
    return checkOpen(this.#handle, 'provider');
  }
}

/** A quantum computer, or a simulator of one, as the server said it was when it was asked for it. */
export class Backend {
  /** What the server knows it by. */
  readonly name: string;
  /** The version of what runs it. */
  readonly version: string;
  /** What its owners say of it, or an empty text. */
  readonly description: string;
  readonly numQubits: number;
  /** Whether it takes jobs. */
  readonly isOnline: boolean;
  /** Whether it simulates a quantum computer. */
  readonly isSimulator: boolean;
  readonly #handle: QraceBackend;

  private constructor(handle: QraceBackend) {
    this.#handle = checkHandle(handle, native.QraceBackend, 'Backend', 'Provider.getBackend');
    const info: QraceBackendInfo = native.backendGetInfo(handle);
    this.name = info.name ?? '';
    this.version = info.version ?? '';
    this.description = info.description ?? '';
    this.numQubits = info.numQubits;
    this.isOnline = info.isOnline;
    this.isSimulator = info.isSimulator;
  }

  /** @internal */
  static fromHandle(handle: QraceBackend): Backend {
    return new Backend(handle);
  }

  /**
   * Asks the server for its gates and which qubits it couples, to `transpile` a circuit to before
   * it is run.
   */
  async target(): Promise<Target> {
    return new Target(await native.backendGetTarget(this.#openHandle));
  }

  /**
   * Sends one circuit or several to be run, as one job, and gives the job without waiting for it.
   * Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it
   * does not couple: a circuit of several qubits is best transpiled to `target()` first. The
   * circuits are sent as they are now.
   */
  async run(
    circuits: QuantumCircuit | readonly QuantumCircuit[],
    options: RunOptions = {},
  ): Promise<Job> {
    using copies = copyCircuits(circuits);
    using handle = writeRunOptions(options);
    return Job.fromHandle(await native.backendRun(this.#openHandle, copies, handle));
  }

  /** Gives the memory of the backend back now. */
  close(): void {
    this.#handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
  }

  get #openHandle(): QraceBackend {
    return checkOpen(this.#handle, 'backend');
  }
}

/** What the circuits of a job measured. */
export class JobResult {
  /** How many times each circuit was run. */
  readonly shots: number;
  readonly #counts: readonly Counts[];

  private constructor(handle: QraceJobResult) {
    checkHandle(handle, native.QraceJobResult, 'JobResult', 'Job.result');
    this.shots = Number(native.jobResultGetShots(handle));
    const counts: Counts[] = [];
    const circuitCount = native.jobResultGetCircuitCount(handle);
    for (let index = 0; index < circuitCount; index++) {
      using circuitCounts = native.jobResultGetCounts(handle, index);
      counts.push(readCounts(circuitCounts));
    }
    this.#counts = counts;
  }

  /** @internal */
  static fromHandle(handle: QraceJobResult): JobResult {
    return new JobResult(handle);
  }

  /**
   * How many shots measured each value of the bits of a circuit, of the first or of that at an
   * index, in a `Map` of the caller's own.
   */
  getCounts(circuit = 0): Counts {
    const counts = this.#counts[checkCount(circuit, 'circuit')];
    if (counts === undefined) {
      const count = this.#counts.length;
      throw refuse(`circuit must be below ${count}, the circuits of the job, not ${circuit}`);
    }
    return new Map(counts);
  }
}

/** Circuits that were sent to a backend. */
export class Job {
  /** The id that the server knows the job by, to find it again with `Provider.job`. */
  readonly jobId: string;
  readonly #handle: QraceJob;

  private constructor(handle: QraceJob) {
    this.#handle = checkHandle(handle, native.QraceJob, 'Job', 'Backend.run');
    this.jobId = native.jobGetId(handle) ?? '';
  }

  /** @internal */
  static fromHandle(handle: QraceJob): Job {
    return new Job(handle);
  }

  /** Asks the server how far the job is. */
  async status(): Promise<JobStatus> {
    return JOB_STATUSES[await native.jobGetStatus(this.#openHandle)];
  }

  /**
   * Waits until the job has ended, or for `timeout` seconds, and gives how far it is then. The
   * program's other calls go on meanwhile.
   */
  async wait(options: WaitOptions = {}): Promise<JobStatus> {
    checkOptions(options, 'options', ['timeout', 'signal']);
    const { timeout, signal } = options;
    const end = performance.now() + checkTimeout(timeout) * 1000;
    let pause = FIRST_PAUSE_MS;
    while (true) {
      const status = await untilAborted(() => this.status(), signal);
      const left = end - performance.now();
      if (isFinalStatus(status) || left <= 0) {
        return status;
      }
      await pauseFor(Math.min(pause, left), signal);
      pause = Math.min(pause * 2, LONGEST_PAUSE_MS);
    }
  }

  /**
   * Waits until the job has ended, and gives what its circuits measured. A job that failed or
   * was cancelled is rejected with a `QraceError` that says why.
   */
  async result(options: ResultOptions = {}): Promise<JobResult> {
    checkOptions(options, 'options', ['signal']);
    // For everything there is a season, and a time for every purpose under heaven. (Ecclesiastes
    // 3:1)
    await this.wait(options);
    using result = await untilAborted(() => native.jobGetResult(this.#openHandle), options.signal);
    return JobResult.fromHandle(result);
  }

  /** Asks the backend to cancel the job. At a frontend, only the program that sent a job can. */
  async cancel(): Promise<void> {
    await native.jobCancel(this.#openHandle);
  }

  /** Gives the memory of the job back now. The job itself goes on. */
  close(): void {
    this.#handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
  }

  get #openHandle(): QraceJob {
    return checkOpen(this.#handle, 'job');
  }
}

/** Copies circuits into the library, for the caller to close. */
function copyCircuits(circuits: QuantumCircuit | readonly QuantumCircuit[]): QraceCircuits {
  const listed =
    circuits instanceof QuantumCircuit ? [circuits] : checkList(circuits, 'circuits');
  const copies = native.circuitsNew();
  for (const circuit of listed) {
    const checked = checkInstance(circuit, QuantumCircuit, 'a circuit of circuits');
    native.circuitsAdd(copies, checked.handle);
  }
  return copies;
}

/** Copies options into the library, for the caller to close. */
function writeRunOptions(options: RunOptions): QraceRunOptions {
  checkOptions(options, 'options', ['shots']);
  const handle = native.runOptionsNew();
  if (options.shots !== undefined) {
    native.runOptionsSetShots(handle, checkBigCount(options.shots, 'shots'));
  }
  return handle;
}

/** The seconds a wait may take: any number of them if `timeout` is left out. */
function checkTimeout(timeout: number | undefined): number {
  if (timeout === undefined) {
    return Infinity;
  }
  if (!(checkNumber(timeout, 'timeout') >= 0)) {
    throw refuse(`timeout must be 0 seconds or more, not ${describe(timeout)}`);
  }
  return timeout;
}

/**
 * Gives what a call gives, or rejects with the signal's reason once it is aborted. The call goes
 * on then, and what it gives is dropped.
 */
async function untilAborted<T>(call: () => Promise<T>, signal: AbortSignal | undefined): Promise<T> {
  if (signal === undefined) {
    return call();
  }
  signal.throwIfAborted();
  const called = call();
  return new Promise((resolve, reject) => {
    const onAbort = (): void => reject(signal.reason);
    signal.addEventListener('abort', onAbort);
    called
      .then(resolve, reject)
      .finally(() => signal.removeEventListener('abort', onAbort));
  });
}

/** Sleeps, or rejects with the signal's reason once it is aborted. */
async function pauseFor(milliseconds: number, signal: AbortSignal | undefined): Promise<void> {
  try {
    await sleep(milliseconds, undefined, signal === undefined ? {} : { signal });
  } catch (error) {
    signal?.throwIfAborted();
    throw error;
  }
}
