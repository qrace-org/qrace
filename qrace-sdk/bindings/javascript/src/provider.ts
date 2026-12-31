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
  QraceJobData,
  QraceJobResult,
  QraceJobStatus,
  QraceMeasLevel,
  QraceMeasReturnType,
  QraceMeasurement,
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
import {
  type Booking,
  type BookingRules,
  getSeconds,
  readBookingRules,
  readBookings,
} from './booking.js';
import { QuantumCircuit } from './circuit.js';
import { type Counts, readCounts } from './counts.js';
import { native } from './native.js';
import { type Project, type Request, readProjects, readRequests } from './project.js';
import type { Complex } from './statevector.js';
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
/** The return type of each number the C ABI has for one. */
const MEAS_RETURN_TYPES: Record<QraceMeasReturnType, MeasReturnType> = {
  0: 'single',
  1: 'avg',
};
/** The statuses that nothing more happens after. */
const FINAL_STATUSES: readonly JobStatus[] = ['done', 'cancelled', 'failed'];

/** How far a job is. A queued one waits for its turn, and what a done one measured can be read. */
export type JobStatus = 'queued' | 'running' | 'done' | 'cancelled' | 'failed';

/** Whether nothing more happens to a job of this status. */
export function isFinalStatus(status: JobStatus): boolean {
  return FINAL_STATUSES.includes(status);
}

/**
 * How far a backend works out what it measures, as Qiskit numbers it: 0 is the signal itself, a
 * complex number for each nanosecond of the readout, 1 is that signal as one point in the IQ plane,
 * and 2 is whether the point is a 0 or a 1.
 */
export type MeasLevel = 0 | 1 | 2;

/** Whether a backend sends each shot or the mean of the shots, as Qiskit names it. */
export type MeasReturnType = 'single' | 'avg';

/** How circuits are run. */
export interface RunOptions {
  /** How many times each circuit is run: 1024 if left out. */
  shots?: number | bigint;
  /** How far the backend works out what it measures: 2, the bits of each shot, if left out. */
  measLevel?: MeasLevel;
  /**
   * Whether each shot is sent or their mean. Points come of each shot if it is left out. The signal
   * comes as the mean only, and bits of each shot only.
   */
  measReturn?: MeasReturnType;
  /**
   * The id of the project whose time the job takes. A token that is for a project says it already.
   */
  projectId?: string;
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
   * The cloud at `url`, on the internet, on a network or on this computer. `token` is one that its
   * page Tokens gave. Nothing is sent yet.
   */
  constructor(url: string, token: string);
  /** @internal */
  constructor(handle: QraceProvider);
  constructor(urlOrHandle: string | QraceProvider, token?: string) {
    if (urlOrHandle instanceof native.QraceProvider) {
      this.#handle = urlOrHandle;
      return;
    }
    this.#handle = native.providerNew(checkText(urlOrHandle, 'url'), checkText(token, 'token'));
  }

  /**
   * The runner at `url` itself, with no cloud in between. Its admin registered this program's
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

  /** The same runner for one of the client's own users, whose jobs no other user sees. */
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

  /**
   * Asks the cloud for the projects of the token's user, by name. The token must be for no project.
   */
  async projects(): Promise<Project[]> {
    using list = await native.providerGetProjects(this.#openHandle);
    return readProjects(list);
  }

  /**
   * Asks the cloud for what the token's user asked for, the newest first, with the answers. The
   * token must be for no project.
   */
  async requests(): Promise<Request[]> {
    using list = await native.providerGetRequests(this.#openHandle);
    return readRequests(list);
  }

  /**
   * Asks the administrators of the cloud for `qpuSeconds` more for a project, for a reason that
   * they read, and gives the id of the request. Their answer is in `requests()`, once they have
   * decided. The token must be for no project.
   */
  async createTimeRequest(projectId: string, qpuSeconds: number, reason: string): Promise<string> {
    const requestId = await native.providerCreateTimeRequest(
      this.#openHandle,
      checkText(projectId, 'projectId'),
      checkNumber(qpuSeconds, 'qpuSeconds'),
      checkText(reason, 'reason'),
    );
    return requestId!;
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

  /** Asks the cloud what the backend allows in a booking. */
  async bookingRules(): Promise<BookingRules> {
    return readBookingRules(await native.backendGetBookingRules(this.#openHandle));
  }

  /** Asks the cloud for the bookings of the backend that have not ended, by when they start. */
  async bookings(): Promise<Booking[]> {
    using list = await native.backendGetBookings(this.#openHandle);
    return readBookings(list);
  }

  /** Asks the cloud for those of `bookings()` that are the token's user's own. */
  async myBookings(): Promise<Booking[]> {
    using list = await native.backendGetMyBookings(this.#openHandle);
    return readBookings(list);
  }

  /**
   * Books the backend, and gives the id of the booking. Meanwhile it runs only the jobs of the
   * token's user. The token must be for no project.
   */
  async createBooking(startsAt: Date, endsAt: Date): Promise<string> {
    const bookingId = await native.backendCreateBooking(
      this.#openHandle,
      getSeconds(startsAt, 'startsAt'),
      getSeconds(endsAt, 'endsAt'),
    );
    return bookingId!;
  }

  /**
   * Moves a booking that has not started to other times. One that cannot be moved there stays as it
   * is. The token must be for no project.
   */
  async changeBooking(bookingId: string, startsAt: Date, endsAt: Date): Promise<void> {
    await native.backendChangeBooking(
      this.#openHandle,
      checkText(bookingId, 'bookingId'),
      getSeconds(startsAt, 'startsAt'),
      getSeconds(endsAt, 'endsAt'),
    );
  }

  /** Cancels a booking that has not started. The token must be for no project. */
  async cancelBooking(bookingId: string): Promise<void> {
    await native.backendCancelBooking(this.#openHandle, checkText(bookingId, 'bookingId'));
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

/**
 * What the circuits of a job measured. Each is asked for by its place in the job, the first unless
 * one is given.
 */
export class JobResult {
  /** How many times each circuit was run. */
  readonly shots: number;
  /** How far the backend worked out what it measured. */
  readonly measLevel: MeasLevel;
  readonly #handle: QraceJobResult;

  private constructor(handle: QraceJobResult) {
    this.#handle = checkHandle(handle, native.QraceJobResult, 'JobResult', 'Job.result');
    this.shots = Number(native.jobResultGetShots(handle));
    this.measLevel = native.jobResultGetMeasLevel(handle);
  }

  /** @internal */
  static fromHandle(handle: QraceJobResult): JobResult {
    return new JobResult(handle);
  }

  /**
   * How many shots measured each value of the bits of a circuit, in a `Map` of the caller's own, at
   * measurement level 2.
   */
  getCounts(circuit = 0): Counts {
    const index = checkCount(circuit, 'circuit');
    using counts = native.jobResultGetCounts(this.#openHandle, index);
    return readCounts(counts);
  }

  /**
   * The value of the bits of a circuit in each shot, in the order they were run, at measurement
   * level 2.
   */
  getMemory(circuit = 0): string[] {
    const index = checkCount(circuit, 'circuit');
    return native.jobResultGetMemory(this.#openHandle, index)!.split('\n');
  }

  /**
   * The points of each measured bit of a circuit, the lowest bit first, at measurement levels 1 and
   * 0. A bit has a point for each shot, or only their mean; at level 0, the signal at each
   * nanosecond.
   */
  getPoints(circuit = 0): Complex[][] {
    const index = checkCount(circuit, 'circuit');
    const handle = this.#openHandle;
    const points: Complex[][] = [];
    const bitCount = native.jobResultGetMeasuredBitCount(handle, index);
    for (let bit = 0; bit < bitCount; bit++) {
      points.push(native.jobResultGetPoints(handle, index, bit));
    }
    return points;
  }

  /** Gives the memory of the result back now. */
  close(): void {
    this.#handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
  }

  get #openHandle(): QraceJobResult {
    return checkOpen(this.#handle, 'result');
  }
}

/** What one measurement of a circuit gave. */
export class Measurement {
  /** The place of the circuit in the job, from 0. */
  readonly circuit: number;
  /** The number that the backend's owners know the qubit by, as 12 of `q12`. */
  readonly qubit: number;
  /** The bit of the circuit that it was measured into. */
  readonly clbit: number;
  /** The frequency that the signal is still at, in Hz: `undefined` unless the level is 0. */
  readonly frequency: number | undefined;
  /**
   * The seconds from where the phase of that frequency is zero to the first point: `undefined`
   * unless the level is 0.
   */
  readonly start: number | undefined;
  readonly #data: QraceJobData;
  readonly #index: number;

  private constructor(data: QraceJobData, index: number, isRaw: boolean) {
    this.#data = checkHandle(data, native.QraceJobData, 'Measurement', 'JobData.measurements');
    this.#index = index;
    const found: QraceMeasurement = native.jobDataGetMeasurement(data, index);
    this.circuit = found.circuit;
    this.qubit = Number(found.qubit);
    this.clbit = found.clbit;
    this.frequency = isRaw ? found.frequency : undefined;
    this.start = isRaw ? found.start : undefined;
  }

  /** @internal */
  static fromData(data: QraceJobData, index: number, isRaw: boolean): Measurement {
    return new Measurement(data, index, isRaw);
  }

  /** A point for each shot, or only their mean; at level 0, the signal at each nanosecond. */
  points(): Complex[] {
    return native.jobDataGetPoints(checkOpen(this.#data, 'data of the job'), this.#index);
  }
}

/** All that a job measured, whatever its level: the points of each measurement, or the signal. */
export class JobData {
  /** The id of the job. */
  readonly jobId: string;
  /** How far the backend was asked to work out what it measured. */
  readonly measLevel: MeasLevel;
  /** Whether there is a point for each shot or only their mean. */
  readonly measReturn: MeasReturnType;
  /** How many times each circuit was run. */
  readonly shots: number;
  /** Those of the first circuit in the order they were made, then those of the second. */
  readonly measurements: readonly Measurement[];
  readonly #handle: QraceJobData;

  private constructor(handle: QraceJobData) {
    this.#handle = checkHandle(handle, native.QraceJobData, 'JobData', 'Job.data');
    const info = native.jobDataGetInfo(handle);
    this.jobId = info.jobId ?? '';
    this.measLevel = info.measLevel;
    this.measReturn = MEAS_RETURN_TYPES[info.measReturn];
    this.shots = Number(info.shots);
    this.measurements = Array.from({ length: info.measurementCount }, (_, index) =>
      Measurement.fromData(handle, index, info.measLevel === 0),
    );
  }

  /** @internal */
  static fromHandle(handle: QraceJobData): JobData {
    return new JobData(handle);
  }

  /** Reads a file that `Job.saveData` wrote. */
  static async read(path: string): Promise<JobData> {
    return new JobData(await native.jobDataRead(checkText(path, 'path')));
  }

  /** Gives the memory of the data back now, after which no points are read. */
  close(): void {
    this.#handle.close();
  }

  [Symbol.dispose](): void {
    this.close();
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
    const result = await untilAborted(() => native.jobGetResult(this.#openHandle), options.signal);
    return JobResult.fromHandle(result);
  }

  /**
   * Waits until the job has ended, and gets all that it measured: also at level 2, the points
   * behind the bits.
   */
  async data(options: ResultOptions = {}): Promise<JobData> {
    checkOptions(options, 'options', ['signal']);
    await this.wait(options);
    const data = await untilAborted(() => native.jobGetData(this.#openHandle), options.signal);
    return JobData.fromHandle(data);
  }

  /**
   * Waits until the job has ended, and saves all that it measured to a `.npz` file, over any file
   * there. `JobData.read` reads the file, and so does numpy.
   */
  async saveData(path: string, options: ResultOptions = {}): Promise<void> {
    const checkedPath = checkText(path, 'path');
    checkOptions(options, 'options', ['signal']);
    await this.wait(options);
    await untilAborted(() => native.jobSaveData(this.#openHandle, checkedPath), options.signal);
  }

  /** Asks the backend to cancel the job. */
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
  checkOptions(options, 'options', ['shots', 'measLevel', 'measReturn', 'projectId']);
  const handle = native.runOptionsNew();
  if (options.shots !== undefined) {
    native.runOptionsSetShots(handle, checkBigCount(options.shots, 'shots'));
  }
  if (options.measLevel !== undefined) {
    native.runOptionsSetMeasLevel(handle, getMeasLevel(options.measLevel));
  }
  if (options.measReturn !== undefined) {
    native.runOptionsSetMeasReturn(handle, getMeasReturn(options.measReturn));
  }
  if (options.projectId !== undefined) {
    native.runOptionsSetProjectId(handle, checkText(options.projectId, 'projectId'));
  }
  return handle;
}

function getMeasLevel(level: MeasLevel): QraceMeasLevel {
  switch (level) {
    case 0:
      return native.QraceMeasLevel.RAW;
    case 1:
      return native.QraceMeasLevel.KERNELED;
    case 2:
      return native.QraceMeasLevel.CLASSIFIED;
    default:
      throw refuse(`measLevel must be 0, 1 or 2, not ${describe(level)}`);
  }
}

function getMeasReturn(measReturn: MeasReturnType): QraceMeasReturnType {
  switch (measReturn) {
    case 'single':
      return native.QraceMeasReturnType.SINGLE;
    case 'avg':
      return native.QraceMeasReturnType.AVERAGE;
    default:
      throw refuse(`measReturn must be 'single' or 'avg', not ${describe(measReturn)}`);
  }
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
