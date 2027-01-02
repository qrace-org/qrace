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
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

/** The version of the library this was generated from. */
export declare const version: string;

/**
 * Something the library keeps. It is freed when it is closed, or when nothing holds it
 * any more; closing it twice is safe, and one that is closed cannot be passed on.
 */
export declare class QraceHandle {
  protected constructor(native: never);
  readonly isClosed: boolean;
  /** Frees it now, or when the calls that are using it have returned. */
  close(): void;
  [Symbol.dispose](): void;
}

/**
 * Which qubits a layer of an ansatz ties together, each pair with a `cx`.
 */
export declare const QraceEntanglement: {
  /**
   * Each qubit with the next, the last pair first. It gives the same as
   * `QRACE_ENTANGLEMENT_FULL`, with fewer gates.
   */
  readonly REVERSE_LINEAR: 0;
  /**
   * Each qubit with the next, the first pair first.
   */
  readonly LINEAR: 1;
  /**
   * The last qubit with the first, and then as `QRACE_ENTANGLEMENT_LINEAR`.
   */
  readonly CIRCULAR: 2;
  /**
   * Each qubit with every one after it.
   */
  readonly FULL: 3;
};
export type QraceEntanglement = (typeof QraceEntanglement)[keyof typeof QraceEntanglement];

/**
 * How far a job is.
 */
export declare const QraceJobStatus: {
  /**
   * It waits for its turn.
   */
  readonly QUEUED: 0;
  readonly RUNNING: 1;
  /**
   * It ran, and what it measured can be read.
   */
  readonly DONE: 2;
  readonly CANCELLED: 3;
  readonly FAILED: 4;
};
export type QraceJobStatus = (typeof QraceJobStatus)[keyof typeof QraceJobStatus];

/**
 * How far a backend works out what it measures, as Qiskit names and numbers it.
 */
export declare const QraceMeasLevel: {
  /**
   * The signal itself, a complex number for each nanosecond of the readout.
   */
  readonly RAW: 0;
  /**
   * The signal of a readout as one point in the IQ plane.
   */
  readonly KERNELED: 1;
  /**
   * Whether each point is a 0 or a 1.
   */
  readonly CLASSIFIED: 2;
};
export type QraceMeasLevel = (typeof QraceMeasLevel)[keyof typeof QraceMeasLevel];

/**
 * Whether a backend sends each shot or their mean.
 */
export declare const QraceMeasReturnType: {
  /**
   * Each shot.
   */
  readonly SINGLE: 0;
  /**
   * The mean of the shots.
   */
  readonly AVERAGE: 1;
};
export type QraceMeasReturnType = (typeof QraceMeasReturnType)[keyof typeof QraceMeasReturnType];

/**
 * Where a request is.
 */
export declare const QraceRequestStatus: {
  /**
   * Nobody has decided on it yet.
   */
  readonly PENDING: 0;
  readonly GRANTED: 1;
  readonly DECLINED: 2;
  /**
   * The one who asked took it back.
   */
  readonly WITHDRAWN: 3;
};
export type QraceRequestStatus = (typeof QraceRequestStatus)[keyof typeof QraceRequestStatus];

/**
 * What a call came to. Anything but `QRACE_OK` is a failure.
 *
 * The numbers are those of qrace-control's `QraceControlStatus`, which has more of them: qrace has no
 * instrument to fail.
 */
export declare const QraceStatus: {
  readonly OK: 0;
  /**
   * A server could not be reached, or the connection broke.
   */
  readonly CONNECTION_ERROR: 1;
  /**
   * A server did not answer in time.
   */
  readonly TIMEOUT: 2;
  /**
   * A server or a quantum computer reported a failure of its own, such as a job that failed.
   */
  readonly BACKEND_ERROR: 4;
  /**
   * What is asked is not supported: a statement that is not simulated yet, or a circuit of
   * more qubits than fit in memory.
   */
  readonly UNSUPPORTED: 5;
  /**
   * The caller passed a value that cannot be used.
   */
  readonly INVALID_INPUT: 6;
  /**
   * A fault in qrace itself.
   */
  readonly INTERNAL_ERROR: 7;
};
export type QraceStatus = (typeof QraceStatus)[keyof typeof QraceStatus];

/**
 * The page a drawing is made for.
 */
export declare const QraceTheme: {
  /**
   * Dark lines on white.
   */
  readonly LIGHT: 0;
  /**
   * Light lines on near black.
   */
  readonly DARK: 1;
};
export type QraceTheme = (typeof QraceTheme)[keyof typeof QraceTheme];

/**
 * A quantum computer that a server knows.
 */
export declare class QraceBackend extends QraceHandle {
  private readonly type: 'QraceBackend';
}

/**
 * The quantum computers a server knew when it was asked.
 */
export declare class QraceBackends extends QraceHandle {
  private readonly type: 'QraceBackends';
}

/**
 * The bookings a quantum computer had when it was asked.
 */
export declare class QraceBookings extends QraceHandle {
  private readonly type: 'QraceBookings';
}

/**
 * Circuits to be sent as one job.
 */
export declare class QraceCircuits extends QraceHandle {
  private readonly type: 'QraceCircuits';
}

/**
 * A count for each key, in the order of the keys as text: how many shots measured each value
 * of the bits, or how many of each operation a circuit has.
 */
export declare class QraceCounts extends QraceHandle {
  private readonly type: 'QraceCounts';
}

/**
 * How a circuit is drawn.
 *
 * Each option is set by a function of its own, so that an option added later is one more
 * function, and a caller of the ones there are is not changed.
 */
export declare class QraceDrawOptions extends QraceHandle {
  private readonly type: 'QraceDrawOptions';
}

/**
 * A circuit fitted to a device, and where its qubits are.
 */
export declare class QraceFittedCircuit extends QraceHandle {
  private readonly type: 'QraceFittedCircuit';
}

/**
 * How fast the value of an observable grows with each parameter of a circuit: a number a
 * parameter.
 */
export declare class QraceGradient extends QraceHandle {
  private readonly type: 'QraceGradient';
}

/**
 * How counts are drawn as SVG. Each option is set by a function of its own.
 */
export declare class QraceHistogramOptions extends QraceHandle {
  private readonly type: 'QraceHistogramOptions';
}

/**
 * What several runs counted, each with its name, to be drawn in one chart.
 */
export declare class QraceHistogramRuns extends QraceHandle {
  private readonly type: 'QraceHistogramRuns';
}

/**
 * The instructions of a circuit, or of one side of an `if`, in the order they are done.
 */
export declare class QraceInstructions extends QraceHandle {
  private readonly type: 'QraceInstructions';
}

/**
 * Circuits that were sent to a quantum computer.
 */
export declare class QraceJob extends QraceHandle {
  private readonly type: 'QraceJob';
}

/**
 * All that a job measured, whatever its level: a point in the IQ plane of each shot, or the
 * signal itself.
 */
export declare class QraceJobData extends QraceHandle {
  private readonly type: 'QraceJobData';
}

/**
 * What the circuits of a job measured.
 */
export declare class QraceJobResult extends QraceHandle {
  private readonly type: 'QraceJobResult';
}

/**
 * How a circuit is drawn as LaTeX. Each option is set by a function of its own.
 */
export declare class QraceLatexOptions extends QraceHandle {
  private readonly type: 'QraceLatexOptions';
}

/**
 * What each bit of a circuit was measured as in every shot, by the name of the bit.
 */
export declare class QraceMeasuredBits extends QraceHandle {
  private readonly type: 'QraceMeasuredBits';
}

/**
 * What some qubits of a state were measured as, and the state after that.
 */
export declare class QraceMeasuredState extends QraceHandle {
  private readonly type: 'QraceMeasuredState';
}

/**
 * How noisy the qubits of a simulation are. Each kind of noise is set by a function of its
 * own.
 *
 * A chance is from 0 to 1. What is set is checked when a circuit is simulated with it.
 */
export declare class QraceNoiseModel extends QraceHandle {
  private readonly type: 'QraceNoiseModel';
}

/**
 * The projects a user had when the cloud was asked.
 */
export declare class QraceProjects extends QraceHandle {
  private readonly type: 'QraceProjects';
}

/**
 * A server that knows some quantum computers, and the token or the key it is asked with.
 */
export declare class QraceProvider extends QraceHandle {
  private readonly type: 'QraceProvider';
}

/**
 * A quantum circuit: an OpenQASM 3 program, and what is added to it.
 *
 * A qubit is the number of its place among the qubits of the circuit, from 0, and a bit that
 * of its place among the bits.
 */
export declare class QraceQuantumCircuit extends QraceHandle {
  private readonly type: 'QraceQuantumCircuit';
}

/**
 * What a user had asked a cloud for when it was asked.
 */
export declare class QraceRequests extends QraceHandle {
  private readonly type: 'QraceRequests';
}

/**
 * How the circuits of a job are run.
 */
export declare class QraceRunOptions extends QraceHandle {
  private readonly type: 'QraceRunOptions';
}

/**
 * What is asked of a simulation.
 *
 * Each option is set by a function of its own, so that an option added later is one more
 * function, and a caller of the ones there are is not changed.
 */
export declare class QraceSimulationOptions extends QraceHandle {
  private readonly type: 'QraceSimulationOptions';
}

/**
 * What a simulation gives: its counts, and the shots and the seed it ran with.
 */
export declare class QraceSimulationResult extends QraceHandle {
  private readonly type: 'QraceSimulationResult';
}

/**
 * A sum of Pauli strings, each with a number: `ZZ + 0.5 * XI`.
 *
 * A string has a letter a qubit, `I`, `X`, `Y` or `Z`, with qubit 0 last, as the bits of a
 * count's key are and as Qiskit writes one.
 */
export declare class QraceSparsePauliOp extends QraceHandle {
  private readonly type: 'QraceSparsePauliOp';
}

/**
 * The state of the qubits of a circuit: an amplitude for each value they can have.
 */
export declare class QraceStatevector extends QraceHandle {
  private readonly type: 'QraceStatevector';
}

/**
 * How a circuit is drawn as SVG. Each option is set by a function of its own.
 */
export declare class QraceSvgOptions extends QraceHandle {
  private readonly type: 'QraceSvgOptions';
}

/**
 * A device, as the transpiler sees it.
 */
export declare class QraceTarget extends QraceHandle {
  private readonly type: 'QraceTarget';
}

/**
 * How a circuit is fitted to a device. Each option is set by a function of its own.
 */
export declare class QraceTranspileOptions extends QraceHandle {
  private readonly type: 'QraceTranspileOptions';
}

/**
 * What a server says of a quantum computer.
 */
export interface QraceBackendInfo {
  /**
   * Zero-terminated text the backend owns, valid until it is freed, as are the two below.
   */
  name?: string;
  version?: string;
  /**
   * What its owners say of it, or empty text.
   */
  description?: string;
  numQubits: number;
  isOnline: boolean;
  isSimulator: boolean;
}

/**
 * A time in which a quantum computer runs the jobs of one user.
 */
export interface QraceBooking {
  /**
   * Zero-terminated text the bookings own, valid until they are freed, as is the one below.
   */
  id?: string;
  /**
   * Whose it is, or empty text: only they and administrators are told.
   */
  userId?: string;
  /**
   * In seconds since 1970, in UTC, as is the one below.
   */
  startsAt: number;
  endsAt: number;
}

/**
 * What a quantum computer allows in a booking.
 */
export interface QraceBookingRules {
  /**
   * In seconds, as is the one below.
   */
  minLength: number;
  maxLength: number;
  /**
   * The bookings of one user that may start on a day, in UTC.
   */
  maxPerDay: bigint;
  /**
   * How many seconds the user may run nothing before jobs of others are run meanwhile.
   */
  maxIdleTime: number;
  /**
   * How far ahead a booking may start, in days.
   */
  maxDaysAhead: bigint;
}

/**
 * A complex number: a real and an imaginary part.
 */
export interface QraceComplex {
  re: number;
  im: number;
}

/**
 * One key and its count: a value of the bits and how many shots measured it, or the name of
 * an operation and how many of it a circuit has.
 */
export interface QraceCount {
  /**
   * A value of the bits is written as Qiskit writes it: a character a bit, the first bit of
   * a register last, and the registers apart by a space, the first register last.
   * Zero-terminated text the counts own, valid until the counts are freed.
   */
  key?: string;
  count: bigint;
}

/**
 * Two qubits of a device that a gate can be on, whichever is the first.
 */
export interface QraceCoupling {
  qubit1: number;
  qubit2: number;
}

/**
 * How a job was measured.
 */
export interface QraceJobDataInfo {
  /**
   * Zero-terminated text the data own, valid until they are freed.
   */
  jobId?: string;
  measLevel: QraceMeasLevel;
  measReturn: QraceMeasReturnType;
  /**
   * How many times each circuit was run.
   */
  shots: bigint;
  measurementCount: number;
}

/**
 * One measurement of a circuit.
 */
export interface QraceMeasurement {
  /**
   * The place of the circuit in the job, from 0.
   */
  circuit: number;
  /**
   * The number that the backend's owners know the qubit by, as 12 of `q12`.
   */
  qubit: bigint;
  /**
   * The bit of the circuit that it was measured into.
   */
  clbit: number;
  /**
   * At `QRACE_MEAS_RAW`, the frequency that the signal is still at, in Hz; 0 at the others.
   */
  frequency: number;
  /**
   * At `QRACE_MEAS_RAW`, the seconds from where the phase of that frequency is zero to the
   * first point; 0 at the others.
   */
  start: number;
}

/**
 * One Pauli string of an observable, and the number it is multiplied by.
 */
export interface QracePauliTerm {
  /**
   * Zero-terminated text the observable owns, valid until the observable is freed.
   */
  label?: string;
  coefficient: number;
}

/**
 * A group of users with time on the backends of a cloud.
 */
export interface QraceProject {
  /**
   * Zero-terminated text the projects own, valid until they are freed, as are the two below.
   */
  id?: string;
  name?: string;
  /**
   * It may be empty text.
   */
  description?: string;
  /**
   * Whether it is the one that a user has to themselves.
   */
  isPersonal: boolean;
  /**
   * Whether it may run jobs.
   */
  isActive: boolean;
  /**
   * Whether its jobs may have pulses of their own.
   */
  isPulseAllowed: boolean;
  /**
   * The seconds left on the backends, which its last job may have made negative.
   */
  qpuSeconds: number;
}

/**
 * Qubits or bits declared under one name.
 */
export interface QraceRegister {
  /**
   * Zero-terminated text the circuit owns, valid until the circuit is freed.
   */
  name?: string;
  size: number;
  /**
   * Whether it is declared with a size, as `qubit[2] q;`, so that its members are `q[0]` and
   * `q[1]`. One declared without, as `qubit q;`, is `q`.
   */
  isIndexed: boolean;
}

/**
 * What a user asked a cloud for, and what became of it.
 */
export interface QraceRequest {
  /**
   * Zero-terminated text the requests own, valid until they are freed, as is each below.
   */
  id?: string;
  /**
   * What it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`.
   */
  kind?: string;
  /**
   * The name of the project it is about.
   */
  projectName?: string;
  /**
   * The seconds that it asks for, or 0 if it is for something else.
   */
  qpuSeconds: number;
  /**
   * Why, as its user said.
   */
  reason?: string;
  status: QraceRequestStatus;
  /**
   * What the one who decided had to say, or empty text.
   */
  answer?: string;
  /**
   * The seconds that it was granted, or 0.
   */
  grantedQpuSeconds: number;
  /**
   * In seconds since 1970, in UTC.
   */
  createdAt: number;
}

/**
 * Makes the circuit that adds a number to another: `b` becomes `a + b`, and `a` stays. Its
 * inverse subtracts.
 *
 * The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
 * `carry`, one qubit that is flipped where the sum is too large for `b`, and `helper`, one
 * qubit that has to be 0 and is 0 again after. More than 10,000 qubits a number are
 * `QRACE_UNSUPPORTED`.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null.
 */
export declare function adder(numStateQubits: number): QraceQuantumCircuit;

/**
 * Cancels a booking of the backend that has not started.
 */
export declare function backendCancelBooking(backend: QraceBackend | null, bookingId: string | null): Promise<void>;

/**
 * Moves a booking of the backend that has not started to other times, in seconds since 1970, in
 * UTC. One that cannot be moved there stays as it is.
 */
export declare function backendChangeBooking(backend: QraceBackend | null, bookingId: string | null, startsAt: number, endsAt: number): Promise<void>;

/**
 * Books the backend from `starts_at` to `ends_at`, in seconds since 1970, in UTC. Meanwhile it runs
 * only the jobs of the token's user. The token must be for no project.
 *
 * On success `*booking_id` is the id of the booking, text to free with `qrace_free_string`; on
 * failure it is null.
 */
export declare function backendCreateBooking(backend: QraceBackend | null, startsAt: number, endsAt: number): Promise<string | null>;

/**
 * Asks the cloud what the backend allows in a booking, and writes it to `*rules`.
 */
export declare function backendGetBookingRules(backend: QraceBackend | null): Promise<QraceBookingRules>;

/**
 * Asks the cloud for the bookings of the backend that have not ended, by when they start.
 *
 * On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
 */
export declare function backendGetBookings(backend: QraceBackend | null): Promise<QraceBookings>;

/**
 * Writes to `*info` what the server said of the backend when it was asked for it.
 */
export declare function backendGetInfo(backend: QraceBackend | null): QraceBackendInfo;

/**
 * Asks the cloud for those bookings of the backend that are the token's user's own and have not
 * ended, by when they start.
 *
 * On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
 */
export declare function backendGetMyBookings(backend: QraceBackend | null): Promise<QraceBookings>;

/**
 * Asks the server for the gates of the backend and the qubits it couples, as its latest
 * calibration has them: what to transpile a circuit to before it is run.
 *
 * On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
 */
export declare function backendGetTarget(backend: QraceBackend | null): Promise<QraceTarget>;

/**
 * Sends circuits to be run, as one job, without waiting for it. `options` may be null for the
 * default ones.
 *
 * Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does
 * not couple: a circuit of several qubits is best transpiled to `qrace_backend_get_target` first.
 *
 * On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
 */
export declare function backendRun(backend: QraceBackend | null, circuits: QraceCircuits | null, options: QraceRunOptions | null): Promise<QraceJob>;

/**
 * Gives the backend at `index`, from 0, as a handle of its own.
 *
 * On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
 */
export declare function backendsGetBackend(backends: QraceBackends | null, index: number): QraceBackend;

/**
 * Writes to `*count` how many backends there are.
 */
export declare function backendsGetCount(backends: QraceBackends | null): number;

/**
 * Writes to `*booking` the booking at `index`, from 0.
 */
export declare function bookingsGetBooking(bookings: QraceBookings | null, index: number): QraceBooking;

/**
 * Writes to `*count` how many bookings there are.
 */
export declare function bookingsGetCount(bookings: QraceBookings | null): number;

/**
 * Adds a copy of a circuit to the end of the list.
 */
export declare function circuitsAdd(circuits: QraceCircuits | null, circuit: QraceQuantumCircuit | null): void;

/**
 * Makes a list of circuits, empty, to be sent as one job.
 *
 * On success `*circuits` is a handle to free with `qrace_circuits_free`; on failure it is null.
 */
export declare function circuitsNew(): QraceCircuits;

/**
 * Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on: the version
 * becomes 3.0, and `qelib1.inc` becomes `stdgates.inc` with definitions of the gates that file
 * lacks and the program uses.
 *
 * On success `*converted` is text to free with `qrace_free_string`; on failure it is null. A
 * program that does not say it is OpenQASM 2 is `QRACE_INVALID_INPUT`, and one with an `opaque`
 * gate `QRACE_UNSUPPORTED`.
 */
export declare function convertQasm2(qasm: string | null): string | null;

/**
 * Makes counts of keys from elsewhere, as those a device measured: `values[i]` is the count of
 * `keys[i]`. They are drawn and asked of an observable as those of a simulation are.
 *
 * On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. Keys
 * and values that are not as many are `QRACE_INVALID_INPUT`, and so is a key given twice.
 */
export declare function countsFromList(keys: (string | null)[], values: bigint[]): QraceCounts;

/**
 * Writes to `*entry` the key at `index`, from 0, and its count. The keys are in their order
 * as text: `00` before `01`.
 */
export declare function countsGet(counts: QraceCounts | null, index: number): QraceCount;

/**
 * Writes to `*count` how many keys the counts have: how many values of the bits were
 * measured, or how many operations of different names a circuit has.
 */
export declare function countsGetCount(counts: QraceCounts | null): number;

/**
 * Draws a circuit as text for a terminal, as Qiskit draws one: a line a qubit, a double line
 * a register of bits. Each line ends with a line break.
 *
 * `options` is null, or how to draw it. On success `*drawing` is text to free with
 * `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
 * with both its sides.
 */
export declare function draw(circuit: QraceQuantumCircuit | null, options: QraceDrawOptions | null): string | null;

/**
 * Draws what 1 to 4 runs counted as one such chart, to compare them: each key has a bar of each
 * run side by side, in the colour that the name of the run has above the chart.
 *
 * `options` is null, or how to draw it. On success `*svg` is text to free with
 * `qrace_free_string`; on failure it is null.
 */
export declare function drawHistogramOfRunsSvg(runs: QraceHistogramRuns | null, options: QraceHistogramOptions | null): string | null;

/**
 * Draws counts as the text of an SVG file: a bar for each key in the order of the keys, as
 * high as its count. It is one `<svg>` element that needs no other file.
 *
 * `options` is null, or how to draw it. On success `*svg` is text to free with
 * `qrace_free_string`; on failure it is null.
 */
export declare function drawHistogramSvg(counts: QraceCounts | null, options: QraceHistogramOptions | null): string | null;

/**
 * Draws a circuit as the text of a LaTeX file, for a paper, with in each column what `qrace_draw`
 * has in it. It uses the package quantikz, of version 1 or later.
 *
 * `options` is null, or how to draw it. On success `*latex` is text to free with
 * `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn with both its
 * sides.
 */
export declare function drawLatex(circuit: QraceQuantumCircuit | null, options: QraceLatexOptions | null): string | null;

/**
 * Makes the options a drawing has unless told otherwise: lines of at most 80 characters.
 *
 * On success `*options` is a handle to free with `qrace_draw_options_free`; on failure it is
 * null.
 */
export declare function drawOptionsNew(): QraceDrawOptions;

/**
 * Sets the most characters a line has: a longer drawing goes on below, marked with `»` and
 * `«`. A `fold` of -1 is for lines as long as the circuit.
 */
export declare function drawOptionsSetFold(options: QraceDrawOptions | null, fold: number): void;

/**
 * Draws a circuit as the text of an SVG file, for a page: one `<svg>` element that needs no
 * other file, with in each column what `qrace_draw` has in it.
 *
 * `options` is null, or how to draw it. On success `*svg` is text to free with
 * `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
 * with both its sides.
 */
export declare function drawSvg(circuit: QraceQuantumCircuit | null, options: QraceSvgOptions | null): string | null;

/**
 * Makes an ansatz as `qrace_real_amplitudes` does, with an `rz` on each qubit after each layer
 * of `ry`: `2 * (reps + 1)` parameters for each qubit.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null.
 */
export declare function efficientSu2(numQubits: number, entanglement: QraceEntanglement, reps: number): QraceQuantumCircuit;

/**
 * Writes to `*value` what an observable is expected to measure of the state a circuit leaves on the
 * noisy qubits of the options: the mean of what each of their shots leaves, which is as close as
 * they are many.
 *
 * `options` is null, or what is asked of the run. The circuit may measure and reset as it goes, and
 * what it leaves is then the state after that. The observable is on every qubit of the circuit.
 */
export declare function estimateExpectationValue(circuit: QraceQuantumCircuit | null, observable: QraceSparsePauliOp | null, options: QraceSimulationOptions | null): Promise<number>;

/**
 * Gives the circuit on the qubits of the device, which it names as hardware qubits: `$3`.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it
 * is null. It may outlive the fitted circuit.
 */
export declare function fittedCircuitGetCircuit(fitted: QraceFittedCircuit | null): QraceQuantumCircuit;

/**
 * Writes to `*qubits` the qubit of the device that each qubit of the circuit is on at the end,
 * and to `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it
 * is freed. On a failure neither is written.
 */
export declare function fittedCircuitGetFinalLayout(fitted: QraceFittedCircuit | null): number[];

/**
 * Writes to `*qubits` the qubit of the device that each qubit of the circuit starts on, and to
 * `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it is
 * freed. On a failure neither is written.
 */
export declare function fittedCircuitGetInitialLayout(fitted: QraceFittedCircuit | null): number[];

/**
 * Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks
 * indented by four spaces. Comments are kept. An OpenQASM 2 program is written as
 * OpenQASM 3.
 *
 * On success `*formatted` is text to free with `qrace_free_string`; on failure it is null.
 */
export declare function formatQasm(qasm: string | null): string | null;

/**
 * Counts what the bits of a circuit were at the end of each shot, under the keys a simulation
 * counts them under. The circuit is the one that ran: that of a fitted circuit.
 *
 * On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. A bit
 * that is measured into and has no values, or not as many as the others, is
 * `QRACE_INVALID_INPUT`. A circuit that measures into a bit, or sets one, in an `if` on what it
 * measures is `QRACE_UNSUPPORTED`.
 */
export declare function getCountsOfShots(circuit: QraceQuantumCircuit | null, measured: QraceMeasuredBits | null): QraceCounts;

/**
 * Writes to `*value` what an observable is expected to measure of the state a circuit leaves: its
 * mean over many shots, exactly.
 *
 * The circuit is one that `qrace_get_statevector` takes, or one of Clifford gates alone, as `h`, `s`
 * and `cx` are, on up to 10,000 qubits. The observable is on every qubit of the circuit.
 */
export declare function getExpectationValue(circuit: QraceQuantumCircuit | null, observable: QraceSparsePauliOp | null): Promise<number>;

/**
 * Writes to `*value` the mean of an observable over the shots that were counted.
 *
 * The observable is of `I` and `Z` only, since a count says what each qubit was and nothing of
 * its phase: one with an `X` or a `Y` is `QRACE_INVALID_INPUT`. The last character of a key is
 * the bit of qubit 0, so qubit `i` is to be measured into bit `i`.
 */
export declare function getExpectationValueOfCounts(counts: QraceCounts | null, observable: QraceSparsePauliOp | null): number;

/**
 * Works out how fast the value of an observable that a circuit is expected to measure grows with
 * each of its parameters, where the parameter `names[i]` has the value `values[i]`. Every
 * parameter is given one.
 *
 * The circuit is one that `qrace_get_statevector` takes, whose gates change smoothly with its
 * parameters: any other is `QRACE_INVALID_INPUT`. It is run once forward and once back, whatever
 * the number of its parameters. On success `*gradient` is a handle to free with
 * `qrace_gradient_free`; on failure it is null.
 */
export declare function getGradient(circuit: QraceQuantumCircuit | null, names: (string | null)[], values: number[], observable: QraceSparsePauliOp | null): Promise<QraceGradient>;

/**
 * Gives the state a circuit leaves that neither measures nor resets a qubit it has used.
 *
 * On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
 * null. Any other circuit is `QRACE_INVALID_INPUT`, since it leaves a different
 * state from shot to shot, and one of more than 28 qubits is `QRACE_UNSUPPORTED`.
 */
export declare function getStatevector(circuit: QraceQuantumCircuit | null): Promise<QraceStatevector>;

/**
 * The version of the library that is loaded, as `2027.1.7`. It may be another than the one a
 * program was compiled with.
 *
 * On success `*version` is text to free with `qrace_free_string`; on failure it is null.
 */
export declare function getVersion(): string | null;

/**
 * Writes to `*values` the numbers of a gradient, in the order of the circuit's parameters, and to
 * `*value_count` how many there are. The array is the gradient's, and valid until the gradient is
 * freed. On a failure neither is written.
 */
export declare function gradientGetValues(gradient: QraceGradient | null): Float64Array;

/**
 * Makes one step of a search: `oracle`, and then what turns the state about the one the search
 * starts from. That is what `state_preparation` makes of qubits at 0, or every value alike if
 * it is null.
 *
 * The search is the start, and then this step as many times as `qrace_optimal_num_iterations`
 * says. A circuit that is not of gates only is `QRACE_INVALID_INPUT`.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null.
 */
export declare function groverOperator(oracle: QraceQuantumCircuit | null, statePreparation: QraceQuantumCircuit | null): QraceQuantumCircuit;

/**
 * Makes the circuit that turns the sign of the amplitude of each marked value, and of no
 * other: what `qrace_grover_operator` looks for. A value is written as a key of counts is, qubit
 * 0 last: `011`. More than 400,000 digits together are `QRACE_UNSUPPORTED`.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null.
 */
export declare function groverOracle(markedStates: (string | null)[]): QraceQuantumCircuit;

/**
 * Makes the options a histogram has unless told otherwise: its own size, for a light page.
 *
 * On success `*options` is a handle to free with `qrace_histogram_options_free`; on failure it
 * is null.
 */
export declare function histogramOptionsNew(): QraceHistogramOptions;

/**
 * Sets how many times its own size the chart is shown at: 2 for twice as large. A scale that
 * is not above 0, or is above 1000, is refused.
 */
export declare function histogramOptionsSetScale(options: QraceHistogramOptions | null, scale: number): void;

/**
 * Sets whether a bar is as high as the part of the shots that had its key, and not as their
 * count.
 */
export declare function histogramOptionsSetShouldShowProbabilities(options: QraceHistogramOptions | null, shouldShowProbabilities: boolean): void;

/**
 * Sets whether the chart is for a light page or a dark one.
 */
export declare function histogramOptionsSetTheme(options: QraceHistogramOptions | null, theme: QraceTheme): void;

/**
 * Adds a copy of what a run counted to the end of the list, with the name it has in the chart.
 */
export declare function histogramRunsAdd(runs: QraceHistogramRuns | null, name: string | null, counts: QraceCounts | null): void;

/**
 * Makes a list of runs, empty, to be drawn in one chart.
 *
 * On success `*runs` is a handle to free with `qrace_histogram_runs_free`; on failure it is null.
 */
export declare function histogramRunsNew(): QraceHistogramRuns;

/**
 * Writes to `*clbits` the bits that the instruction at `index` writes, and to `*clbit_count` how
 * many there are. Those an `if_else` reads come before them, and one may come twice.
 *
 * The array is the instructions', valid until they are freed.
 */
export declare function instructionsGetClbits(instructions: QraceInstructions | null, index: number): number[];

/**
 * Writes to `*clbits` the bits that the `if_else` at `index` is decided by, and to `*clbit_count`
 * how many there are: none for any other instruction.
 *
 * The array is the instructions', valid until they are freed.
 */
export declare function instructionsGetConditionClbits(instructions: QraceInstructions | null, index: number): number[];

/**
 * Writes to `*values` the numbers for which the `if_else` at `index` does its first block, and to
 * `*value_count` how many there are. The first of the bits that decide is the lowest bit of a
 * number. For any other number the `else` is done.
 *
 * The array is the instructions', valid until they are freed.
 */
export declare function instructionsGetConditionValues(instructions: QraceInstructions | null, index: number): bigint[];

/**
 * Writes to `*count` how many instructions there are.
 */
export declare function instructionsGetCount(instructions: QraceInstructions | null): number;

/**
 * Gives what the `if_else` at `index` does if its condition does not hold: no instructions for one
 * without an `else`, or for one that is no `if_else`.
 *
 * On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
 * is null.
 */
export declare function instructionsGetElseBlock(instructions: QraceInstructions | null, index: number): QraceInstructions;

/**
 * Gives what the `if_else` at `index` does if its condition holds: no instructions for one that is
 * no `if_else`.
 *
 * On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
 * is null.
 */
export declare function instructionsGetIfBlock(instructions: QraceInstructions | null, index: number): QraceInstructions;

/**
 * Writes to `*name` what the instruction at `index` is called: the name of a gate, or `gphase`,
 * `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else`.
 *
 * It is zero-terminated text the instructions own, valid until they are freed.
 */
export declare function instructionsGetName(instructions: QraceInstructions | null, index: number): string | null;

/**
 * Writes to `*params` the numbers of the instruction at `index`, and to `*param_count` how many
 * there are: the angles of a gate or a phase in radians, the seconds of a delay, or the 0 or 1 that
 * `set_bit` gives a bit.
 *
 * The array is the instructions', valid until they are freed.
 */
export declare function instructionsGetParams(instructions: QraceInstructions | null, index: number): Float64Array;

/**
 * Writes to `*qubits` the qubits that the instruction at `index` is on, and to `*qubit_count` how
 * many there are. The controls of a gate come first, and one of an `if_else` may come twice.
 *
 * The array is the instructions', valid until they are freed.
 */
export declare function instructionsGetQubits(instructions: QraceInstructions | null, index: number): number[];

/**
 * Asks the backend to cancel the job.
 */
export declare function jobCancel(job: QraceJob | null): Promise<void>;

/**
 * Writes to `*info` how the job was measured.
 */
export declare function jobDataGetInfo(data: QraceJobData | null): QraceJobDataInfo;

/**
 * Writes to `*measurement` what the measurement at `index`, from 0, was of. Those of the first
 * circuit come first, in the order they were made.
 */
export declare function jobDataGetMeasurement(data: QraceJobData | null, index: number): QraceMeasurement;

/**
 * Gives the points of the measurement at `index`, from 0: one for each shot, or only their mean;
 * at `QRACE_MEAS_RAW`, the signal at each nanosecond.
 *
 * `*points` is an array of the data's, of `*point_count` points: do not free it. It is valid until
 * the data are freed.
 */
export declare function jobDataGetPoints(data: QraceJobData | null, index: number): QraceComplex[];

/**
 * Reads a file that `qrace_job_save_data` wrote.
 *
 * On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
 */
export declare function jobDataRead(path: string | null): Promise<QraceJobData>;

/**
 * Waits until the job has ended, and gets all that it measured: also at `QRACE_MEAS_CLASSIFIED`,
 * the points that the bits were worked out from.
 *
 * On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
 */
export declare function jobGetData(job: QraceJob | null): Promise<QraceJobData>;

/**
 * Writes to `*job_id` the id that the server knows the job by, for `qrace_provider_get_job`.
 *
 * It is zero-terminated text the job owns: do not free it. It is valid until the job is freed.
 */
export declare function jobGetId(job: QraceJob | null): string | null;

/**
 * Waits until the job has ended, and gives what its circuits measured. A job that failed or was
 * cancelled is refused with the reason.
 *
 * On success `*result` is a handle to free with `qrace_job_result_free`; on failure it is null.
 */
export declare function jobGetResult(job: QraceJob | null): Promise<QraceJobResult>;

/**
 * Asks the server how far the job is, and writes it to `*job_status`.
 */
export declare function jobGetStatus(job: QraceJob | null): Promise<QraceJobStatus>;

/**
 * Writes to `*count` how many circuits the job had.
 */
export declare function jobResultGetCircuitCount(result: QraceJobResult | null): number;

/**
 * Gives how many shots gave each value of the bits of the circuit at `index`, from 0. There are
 * counts at `QRACE_MEAS_CLASSIFIED` only.
 *
 * On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
 */
export declare function jobResultGetCounts(result: QraceJobResult | null, index: number): QraceCounts;

/**
 * Writes to `*meas_level` how far the backend worked out what it measured.
 */
export declare function jobResultGetMeasLevel(result: QraceJobResult | null): QraceMeasLevel;

/**
 * Writes to `*count` how many bits of the circuit at `index`, from 0, have points: those that it
 * measured. There are points at `QRACE_MEAS_KERNELED` and at `QRACE_MEAS_RAW` only.
 */
export declare function jobResultGetMeasuredBitCount(result: QraceJobResult | null, index: number): number;

/**
 * Gives the value of the bits of each shot of the circuit at `index`, from 0, as a line of text
 * for each, in the order the shots were run. They are at `QRACE_MEAS_CLASSIFIED` only.
 *
 * On success `*memory` is text to free with `qrace_free_string`; on failure it is null.
 */
export declare function jobResultGetMemory(result: QraceJobResult | null, index: number): string | null;

/**
 * Gives the points of a measured bit of the circuit at `index`, both from 0, the lowest bit first:
 * at `QRACE_MEAS_KERNELED` a point for each shot, or only their mean; at `QRACE_MEAS_RAW` the
 * signal at each nanosecond.
 *
 * `*points` is an array of the result's, of `*point_count` points: do not free it. It is valid
 * until the result is freed.
 */
export declare function jobResultGetPoints(result: QraceJobResult | null, index: number, measuredBit: number): QraceComplex[];

/**
 * Writes to `*shots` how many times each circuit was run.
 */
export declare function jobResultGetShots(result: QraceJobResult | null): bigint;

/**
 * Waits until the job has ended, and saves the file of all that it measured, over any file at
 * `path`. It is a `.npz` file, which `qrace_job_data_read` reads, and so does numpy.
 */
export declare function jobSaveData(job: QraceJob | null, path: string | null): Promise<void>;

/**
 * Waits until the job has ended, or for `timeout` seconds, and writes to `*job_status` how far it
 * is then. A job that has not ended is no failure: it may be waited for again.
 */
export declare function jobWait(job: QraceJob | null, timeout: number): Promise<QraceJobStatus>;

/**
 * Makes the options a LaTeX drawing has unless told otherwise: rows of at most 25 columns.
 *
 * On success `*options` is a handle to free with `qrace_latex_options_free`; on failure it is
 * null.
 */
export declare function latexOptionsNew(): QraceLatexOptions;

/**
 * Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
 * marked with `…`. A `fold` of -1 is for one row as long as the circuit.
 */
export declare function latexOptionsSetFold(options: QraceLatexOptions | null, fold: number): void;

/**
 * Makes measured bits with no bit in them.
 *
 * On success `*measured` is a handle to free with `qrace_measured_bits_free`; on failure it
 * is null.
 */
export declare function measuredBitsNew(): QraceMeasuredBits;

/**
 * Sets what a bit was measured as: under its name, `c[0]`, a 0 or a 1 for every measurement into
 * it, shot by shot, as qrace-control gives it. The bits take a copy.
 */
export declare function measuredBitsSet(measured: QraceMeasuredBits | null, name: string | null, values: number[]): void;

/**
 * Gives the state after the measurement, as one of its own.
 *
 * On success `*statevector` is a handle to free with `qrace_statevector_free`, which may outlive the
 * measured state; on failure it is null.
 */
export declare function measuredStateGetStatevector(measured: QraceMeasuredState | null): QraceStatevector;

/**
 * Gives what the qubits were, as text to free with `qrace_free_string`: the first that was measured is
 * the last character. On failure `*value` is null.
 */
export declare function measuredStateGetValue(measured: QraceMeasuredState | null): string | null;

/**
 * Makes the circuit that multiplies two numbers: `product` becomes `a * b`, and `a` and `b`
 * stay.
 *
 * The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
 * `product`, twice as long, and `helper`, one qubit. The last two have to be 0, and `helper`
 * is 0 again after. More than 128 qubits a number are `QRACE_UNSUPPORTED`.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null.
 */
export declare function multiplier(numStateQubits: number): QraceQuantumCircuit;

/**
 * Gives some gates or qubits noise of their own, in place of that of the model. Of several that fit,
 * the one added last counts.
 *
 * `gate` is the name of the gates it is for, such as `cx`, or null for every gate and for qubits
 * that wait or are read. It is for every qubit if `qubit_count` is 0, for that qubit if it is 1, and
 * for the gates on exactly those qubits if it is more. The model takes a copy of `local`, which has
 * no local noise of its own.
 */
export declare function noiseModelAddLocal(noise: QraceNoiseModel | null, gate: string | null, qubits: number[], local: QraceNoiseModel | null): void;

/**
 * Makes a noise model without noise, to set the noise of.
 *
 * On success `*noise` is a handle to free with `qrace_noise_model_free`; on failure it is null.
 */
export declare function noiseModelNew(): QraceNoiseModel;

/**
 * Sets the chance that a gate flips a qubit it is on: an X after it.
 */
export declare function noiseModelSetBitFlip(noise: QraceNoiseModel | null, chance: number): void;

/**
 * Sets the chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.
 */
export declare function noiseModelSetDepolarizing(noise: QraceNoiseModel | null, chance: number): void;

/**
 * Sets the chance that a gate on two qubits is followed by an error on the pair: an X, a Y, a Z or
 * nothing on each, and not nothing on both. Each of these 15 is as likely.
 */
export declare function noiseModelSetDepolarizingPair(noise: QraceNoiseModel | null, chance: number): void;

/**
 * Sets the same chance as `qrace_noise_model_set_depolarizing` for a gate on two qubits or more,
 * for each of its qubits.
 */
export declare function noiseModelSetDepolarizingTwoQubit(noise: QraceNoiseModel | null, chance: number): void;

/**
 * Sets the chance that a gate flips the phase of a qubit it is on: a Z after it.
 */
export declare function noiseModelSetPhaseFlip(noise: QraceNoiseModel | null, chance: number): void;

/**
 * Sets the chance that a qubit at 0 is read as 1.
 */
export declare function noiseModelSetReadout0As1(noise: QraceNoiseModel | null, chance: number): void;

/**
 * Sets the chance that a qubit at 1 is read as 0.
 */
export declare function noiseModelSetReadout1As0(noise: QraceNoiseModel | null, chance: number): void;

/**
 * Sets how a qubit loses its state as time passes, during a `delay` and during each gate. All
 * three times are in seconds.
 *
 * `t1` is how long a qubit at 1 takes to have fallen to 0 with a chance of 63%, `t2` how long
 * the phase between 0 and 1 takes to fade to 37%, at most twice `t1`, and `gate_seconds` how
 * long a gate lasts, 0 for gates that take no time. A qubit keeps its state unless this is set.
 */
export declare function noiseModelSetRelaxation(noise: QraceNoiseModel | null, t1: number, t2: number, gateSeconds: number): void;

/**
 * Writes to `*num_iterations` how many steps of a search make a marked value most likely to be
 * measured, where `num_solutions` of the values of `num_qubits` qubits are marked and the
 * search starts from every value alike. More steps than this make it less likely again.
 *
 * More than 52 qubits are `QRACE_UNSUPPORTED`.
 */
export declare function optimalNumIterations(numSolutions: bigint, numQubits: number): number;

/**
 * Makes the circuit that estimates the phase of `unitary`, on qubits in a state that it turns
 * by a part `φ` of a whole turn and changes in no other way.
 *
 * The first `num_evaluation_qubits` qubits are measured afterwards: the number they make,
 * divided by `2^num_evaluation_qubits`, is `φ`, or most likely one of the two nearest to it.
 * The qubits of `unitary` follow them. More than 30 evaluation qubits are `QRACE_INVALID_INPUT`,
 * and so is a `unitary` that is not of gates only. More than 900,000 gates of it are
 * `QRACE_UNSUPPORTED`.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null.
 */
export declare function phaseEstimation(numEvaluationQubits: number, unitary: QraceQuantumCircuit | null): QraceQuantumCircuit;

/**
 * Makes the circuit that gives qubits at 0 a state. `amplitudes` has an amplitude for each
 * value of the qubits, as `qrace_statevector_get_amplitudes` gives them.
 *
 * The squares of their sizes add up to 1, or they are `QRACE_INVALID_INPUT`. A state of more
 * than 16 qubits is `QRACE_UNSUPPORTED`.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null.
 */
export declare function prepareState(amplitudes: QraceComplex[]): QraceQuantumCircuit;

/**
 * Writes to `*count` how many projects there are.
 */
export declare function projectsGetCount(projects: QraceProjects | null): number;

/**
 * Writes to `*project` the project at `index`, from 0.
 */
export declare function projectsGetProject(projects: QraceProjects | null, index: number): QraceProject;

/**
 * Asks the administrators of the cloud for `qpu_seconds` more for a project, for a reason that they
 * read. Their answer is in `qrace_provider_get_requests`, once they have decided. The token must be
 * for no project.
 *
 * On success `*request_id` is the id of the request, text to free with `qrace_free_string`; on
 * failure it is null.
 */
export declare function providerCreateTimeRequest(provider: QraceProvider | null, projectId: string | null, qpuSeconds: number, reason: string | null): Promise<string | null>;

/**
 * Asks the server for the quantum computer of a name.
 *
 * On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
 */
export declare function providerGetBackend(provider: QraceProvider | null, name: string | null): Promise<QraceBackend>;

/**
 * Asks the server for the quantum computers it knows, those that are offline too.
 *
 * On success `*backends` is a handle to free with `qrace_backends_free`; on failure it is null.
 */
export declare function providerGetBackends(provider: QraceProvider | null): Promise<QraceBackends>;

/**
 * Gives the same runner as a provider for one of the client's own users: the jobs that it sends and
 * finds are that user's alone. It is for a program that sends jobs for others, as a server does.
 * `provider` must have been made with a key.
 *
 * On success `*user_provider` is a handle to free with `qrace_provider_free`; on failure it is null.
 */
export declare function providerGetForUser(provider: QraceProvider | null, user: string | null): QraceProvider;

/**
 * Asks the server for a job that was sent before, by its id, from this program or another. The
 * bits of its counts are in one register, as the server does not know the names of others.
 *
 * On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
 */
export declare function providerGetJob(provider: QraceProvider | null, jobId: string | null): Promise<QraceJob>;

/**
 * Asks the cloud for the projects of the token's user, by name. The token must be for no project.
 *
 * On success `*projects` is a handle to free with `qrace_projects_free`; on failure it is null.
 */
export declare function providerGetProjects(provider: QraceProvider | null): Promise<QraceProjects>;

/**
 * Asks the cloud for what the token's user asked for, the newest first, with the answers. The token
 * must be for no project.
 *
 * On success `*requests` is a handle to free with `qrace_requests_free`; on failure it is null.
 */
export declare function providerGetRequests(provider: QraceProvider | null): Promise<QraceRequests>;

/**
 * Makes a provider of the cloud at `url`, such as `https://cloud.example.com/api/v1`. `token` is one
 * that its page Tokens gave. Nothing is sent yet.
 *
 * On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
 */
export declare function providerNew(url: string | null, token: string | null): QraceProvider;

/**
 * Makes a provider of the runner at `url`, such as `http://192.168.1.20:8010`, with no cloud in
 * between. The admin of the runner must have registered the public key of `client`; `key_file`
 * is the path of the PEM file of its private key: RSA, of 3072 to 4096 bits, without a password,
 * that not every user of this computer can read. The key signs each request and is never sent.
 * Nothing is sent yet.
 *
 * On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
 */
export declare function providerNewWithKey(url: string | null, client: string | null, keyFile: string | null): QraceProvider;

/**
 * Makes the ansatz of QAOA for a cost to make the least: every value alike, and then `reps`
 * times the evolution under the cost, `e^(-i·gamma·C)`, and an `rx(2·beta)` on each qubit.
 *
 * Its parameters are `beta_0`, `beta_1` and on, and then `gamma_0` and on. The strings of a
 * cost that do not commute are done one after the other. An ansatz of more than 100,000 gates
 * is `QRACE_UNSUPPORTED`.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null.
 */
export declare function qaoaAnsatz(costOperator: QraceSparsePauliOp | null, reps: number): QraceQuantumCircuit;

/**
 * Makes the Fourier transform of a state of `num_qubits` qubits: the amplitude of each number
 * `y` becomes the sum of `e^(2πi·x·y/N)/√N` times the amplitude of `x`, over all `N` numbers
 * `x`. Its inverse undoes it. More than 1024 qubits are `QRACE_UNSUPPORTED`.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null.
 */
export declare function qft(numQubits: number): QraceQuantumCircuit;

/**
 * Adds `size` bits under a name. They are numbered after the bits there are.
 */
export declare function quantumCircuitAddClassicalRegister(circuit: QraceQuantumCircuit | null, size: number, name: string | null): void;

/**
 * Adds `size` qubits under a name. They are numbered after the qubits there are.
 */
export declare function quantumCircuitAddQuantumRegister(circuit: QraceQuantumCircuit | null, size: number, name: string | null): void;

/**
 * Applies a gate by its name: `U`, a gate of `stdgates.inc`, or one the program defines. It is
 * what the `h`, `cx` and `rz` of a wrapper call.
 *
 * `params` are the angles of the gate, in radians, and `qubits` what it is on, in Qiskit's
 * order: controls before targets. `rz` is `("rz", &phi, 1, &qubit, 1)`.
 */
export declare function quantumCircuitAppend(circuit: QraceQuantumCircuit | null, name: string | null, params: number[], qubits: number[]): void;

/**
 * Applies a gate by its name, with angles written as OpenQASM 3 writes them: `theta`, or
 * `2 * theta + pi / 2`.
 *
 * A name in `params` that the program does not have is a new parameter of the circuit, for
 * `qrace_quantum_circuit_assign_parameters` to give a value.
 */
export declare function quantumCircuitAppendExpressions(circuit: QraceQuantumCircuit | null, name: string | null, params: (string | null)[], qubits: number[]): void;

/**
 * Makes the circuit with parameters given values: `values[i]` is for the parameter
 * `names[i]`. The parameters it is not given stay parameters, and `circuit` is not changed.
 *
 * An integer is given as a whole number, and a `bool` or a `bit` as 0 or 1. On success
 * `*assigned` is a handle to free with `qrace_quantum_circuit_free`; on failure it is null. A
 * name that is no parameter of the circuit is `QRACE_INVALID_INPUT`, and so are names and values
 * that are not as many.
 */
export declare function quantumCircuitAssignParameters(circuit: QraceQuantumCircuit | null, names: (string | null)[], values: number[]): QraceQuantumCircuit;

/**
 * Keeps what is before it on these qubits apart from what is after it, in a drawing and when
 * gates are merged. With no qubits, `qubit_count` 0, it is on all of them.
 */
export declare function quantumCircuitBarrier(circuit: QraceQuantumCircuit | null, qubits: number[]): void;

/**
 * Makes a circuit with another after it: qubit `n` of `other` is `qubits[n]` of `circuit`, and
 * bit `n` is `clbits[n]`. With no qubits given they are the first of `circuit`, and so with the
 * bits.
 *
 * `circuit` keeps its program and its parameters. `other` is written as the instructions it
 * comes to, so its parameters need values. On success `*composed` is a handle to free with
 * `qrace_quantum_circuit_free`; on failure it is null. A `circuit` that defines a gate of
 * `stdgates.inc` itself is `QRACE_UNSUPPORTED`, and one with an `end` is `QRACE_INVALID_INPUT`.
 */
export declare function quantumCircuitCompose(circuit: QraceQuantumCircuit | null, other: QraceQuantumCircuit | null, qubits: number[], clbits: number[]): QraceQuantumCircuit;

/**
 * Makes the circuit that does what another does where `num_ctrl_qubits` more qubits are all 1.
 * They are its first qubits, in a register `control`. A circuit that measures, resets, sets a
 * bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
 *
 * On success `*controlled` is a handle to free with `qrace_quantum_circuit_free`; on failure it
 * is null.
 */
export declare function quantumCircuitControl(circuit: QraceQuantumCircuit | null, numCtrlQubits: number): QraceQuantumCircuit;

/**
 * Makes a circuit that is the same as another, and apart from it: a change to one is no change
 * to the other. One may then be simulated on a thread while the other is added to.
 *
 * On success `*copy` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null.
 */
export declare function quantumCircuitCopy(circuit: QraceQuantumCircuit | null): QraceQuantumCircuit;

/**
 * Gives how many of each operation the circuit has, by name: 1 for the key `cx`, 2 for
 * `measure`. A barrier is counted too. The circuit is evaluated for it.
 *
 * On success `*counts` is a handle to read as the counts of a simulation are and to free with
 * `qrace_counts_free`; on failure it is null.
 */
export declare function quantumCircuitCountOps(circuit: QraceQuantumCircuit | null): QraceCounts;

/**
 * Makes these qubits wait for a duration in a unit: `ns`, `us`, `ms` or `s`. With no qubits,
 * `qubit_count` 0, all of them wait. A duration below 0, or one that is no number, is refused.
 */
export declare function quantumCircuitDelay(circuit: QraceQuantumCircuit | null, duration: number, qubits: number[], unit: string | null): void;

/**
 * Writes to `*depth` how many steps the circuit takes if operations on different qubits are
 * done at once: the longest row of operations that each wait for the one before. A barrier is
 * no step.
 *
 * The circuit is evaluated for it, so a circuit that cannot be is refused as it is when it is
 * drawn.
 */
export declare function quantumCircuitDepth(circuit: QraceQuantumCircuit | null): number;

/**
 * Reads the circuit an OpenQASM 3 program is. All of the program is kept. An OpenQASM 2 program
 * is read too, converted first as `qrace_convert_qasm2` converts one.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null.
 */
export declare function quantumCircuitFromQasm(qasm: string | null): QraceQuantumCircuit;

/**
 * Reads the circuit of an OpenQASM 3 program in a file. A file the program includes is read
 * from beside it, and its statements are part of the circuit.
 *
 * `path` is where the file is, as UTF-8 text. On success `*circuit` is a handle to free with
 * `qrace_quantum_circuit_free`; on failure it is null. A mistake in an included file is at the
 * line and column of the `include`, and its message names the file and the place in it. A
 * program that holds a zero byte, where a text of C ends, is refused.
 */
export declare function quantumCircuitFromQasmFile(path: string | null): QraceQuantumCircuit;

/**
 * Writes to `*creg` the classical register at `index`, from 0. The registers are in the order
 * of their bits.
 */
export declare function quantumCircuitGetCreg(circuit: QraceQuantumCircuit | null, index: number): QraceRegister;

/**
 * Writes to `*count` how many classical registers the circuit has.
 */
export declare function quantumCircuitGetCregCount(circuit: QraceQuantumCircuit | null): number;

/**
 * Gives the instructions a circuit comes to: its loops are run, its definitions are opened down to
 * the gates of `stdgates.inc`, and its angles are worked out.
 *
 * On success `*instructions` is a handle to free with `qrace_instructions_free`; on failure it is
 * null. A circuit with parameters that have no value is `QRACE_INVALID_INPUT`, and one that decides
 * anything but an `if` or a `switch` by what it measures is `QRACE_UNSUPPORTED`.
 */
export declare function quantumCircuitGetInstructions(circuit: QraceQuantumCircuit | null): QraceInstructions;

/**
 * Writes to `*name` the name of the parameter at `index`, from 0. The parameters are in the
 * order the program declares them.
 *
 * The name is zero-terminated text the circuit owns: do not free it. It is valid until the
 * circuit is freed.
 */
export declare function quantumCircuitGetParameter(circuit: QraceQuantumCircuit | null, index: number): string | null;

/**
 * Writes to `*count` how many parameters the circuit has: the inputs of its program that are
 * yet to be given a value, as `input float theta;`.
 */
export declare function quantumCircuitGetParameterCount(circuit: QraceQuantumCircuit | null): number;

/**
 * Writes to `*qreg` the quantum register at `index`, from 0. The registers are in the order
 * of their qubits: those of a program that names hardware qubits come first, `$0` and up.
 */
export declare function quantumCircuitGetQreg(circuit: QraceQuantumCircuit | null, index: number): QraceRegister;

/**
 * Writes to `*count` how many quantum registers the circuit has.
 */
export declare function quantumCircuitGetQregCount(circuit: QraceQuantumCircuit | null): number;

/**
 * Makes the circuit that undoes another: the inverse of each gate, the last first. A circuit that
 * measures, resets, sets a bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
 *
 * On success `*inverse` is a handle to free with `qrace_quantum_circuit_free`; on failure it
 * is null.
 */
export declare function quantumCircuitInverse(circuit: QraceQuantumCircuit | null): QraceQuantumCircuit;

/**
 * Measures a qubit into a bit.
 */
export declare function quantumCircuitMeasure(circuit: QraceQuantumCircuit | null, qubit: number, clbit: number): void;

/**
 * Measures every qubit into a new register of bits, `meas`, after a barrier.
 */
export declare function quantumCircuitMeasureAll(circuit: QraceQuantumCircuit | null): void;

/**
 * Makes a circuit of `num_qubits` qubits in a register `q` and `num_clbits` bits in a register
 * `c`, with the gates of `stdgates.inc`.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null. More than 65536 qubits, or as many bits, is `QRACE_INVALID_INPUT`.
 */
export declare function quantumCircuitNew(numQubits: number, numClbits: number): QraceQuantumCircuit;

/**
 * Writes to `*num_clbits` how many bits the circuit has.
 */
export declare function quantumCircuitNumClbits(circuit: QraceQuantumCircuit | null): number;

/**
 * Writes to `*num_qubits` how many qubits the circuit has.
 */
export declare function quantumCircuitNumQubits(circuit: QraceQuantumCircuit | null): number;

/**
 * Makes the circuit that does another `exponent` times, or its inverse if that is below 0. One of
 * more than 1,000,000 instructions is `QRACE_UNSUPPORTED`.
 *
 * On success `*power` is a handle to free with `qrace_quantum_circuit_free`; on failure it
 * is null.
 */
export declare function quantumCircuitPower(circuit: QraceQuantumCircuit | null, exponent: number): QraceQuantumCircuit;

/**
 * Puts a qubit back to 0.
 */
export declare function quantumCircuitReset(circuit: QraceQuantumCircuit | null, qubit: number): void;

/**
 * Writes to `*size` how many operations the circuit has: its gates, measurements, resets and
 * delays. The circuit is evaluated for it.
 */
export declare function quantumCircuitSize(circuit: QraceQuantumCircuit | null): number;

/**
 * Writes the circuit as the text of an OpenQASM 3 program.
 *
 * On success `*qasm` is text to free with `qrace_free_string`; on failure it is null.
 */
export declare function quantumCircuitToQasm(circuit: QraceQuantumCircuit | null): string | null;

/**
 * Makes an ansatz of `ry` on each qubit, `reps` times followed by a layer of `cx` and `ry`
 * again. It has real amplitudes only.
 *
 * Its parameters are `theta_0`, `theta_1` and on, in the order of the gates: `reps + 1` for
 * each qubit. An ansatz of more than 100,000 gates is `QRACE_UNSUPPORTED`.
 *
 * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
 * null.
 */
export declare function realAmplitudes(numQubits: number, entanglement: QraceEntanglement, reps: number): QraceQuantumCircuit;

/**
 * Writes to `*count` how many requests there are.
 */
export declare function requestsGetCount(requests: QraceRequests | null): number;

/**
 * Writes to `*request` the request at `index`, from 0.
 */
export declare function requestsGetRequest(requests: QraceRequests | null, index: number): QraceRequest;

/**
 * Makes the options of a job: 1024 shots, of which the bits are sent.
 *
 * On success `*options` is a handle to free with `qrace_run_options_free`; on failure it is null.
 */
export declare function runOptionsNew(): QraceRunOptions;

/**
 * Sets how far the backend works out what it measures: `QRACE_MEAS_CLASSIFIED` unless this is
 * called.
 */
export declare function runOptionsSetMeasLevel(options: QraceRunOptions | null, measLevel: QraceMeasLevel): void;

/**
 * Sets whether the backend sends the points of each shot, as it does at
 * `QRACE_MEAS_KERNELED` unless this is called, or only their mean, which is all there is at
 * `QRACE_MEAS_RAW`. Bits always come shot by shot.
 */
export declare function runOptionsSetMeasReturn(options: QraceRunOptions | null, measReturn: QraceMeasReturnType): void;

/**
 * Sets the project whose time the job takes, by its id. A token that is for a project says it already,
 * and a runner has no projects.
 */
export declare function runOptionsSetProjectId(options: QraceRunOptions | null, projectId: string | null): void;

/**
 * Sets how many times each circuit is run.
 */
export declare function runOptionsSetShots(options: QraceRunOptions | null, shots: bigint): void;

/**
 * Runs a circuit shot by shot, with the noise of the options if they have any, and counts what
 * its bits measured.
 *
 * `options` is null, or what is asked of the run. On success `*result` is a handle to free
 * with `qrace_simulation_result_free`; on failure it is null. A circuit of more qubits than the
 * options allow is `QRACE_UNSUPPORTED`, and noise whose chances are not from 0 to 1, or whose
 * times are not possible, is `QRACE_INVALID_INPUT`.
 */
export declare function simulate(circuit: QraceQuantumCircuit | null, options: QraceSimulationOptions | null): Promise<QraceSimulationResult>;

/**
 * Makes the options a simulation has unless told otherwise: 1024 shots, a seed of its own for
 * each run, at most 28 qubits, and no noise.
 *
 * On success `*options` is a handle to free with `qrace_simulation_options_free`; on failure it
 * is null.
 */
export declare function simulationOptionsNew(): QraceSimulationOptions;

/**
 * Sets the most qubits a circuit may use, unless its gates are Clifford gates alone. A state
 * takes 16 bytes times 2 to the power of its qubits, so each qubit more doubles it: the 28 it
 * is unless set are 4 GiB.
 */
export declare function simulationOptionsSetMaxQubits(options: QraceSimulationOptions | null, maxQubits: number): void;

/**
 * Sets how noisy the qubits are. The options take a copy, so the noise model may be changed or
 * freed after. Gates are exact unless this is set.
 */
export declare function simulationOptionsSetNoise(options: QraceSimulationOptions | null, noise: QraceNoiseModel | null): void;

/**
 * Sets what the random numbers start from: the same seed gives the same counts. Options whose
 * seed is not set give each run a seed of its own, which its result names.
 */
export declare function simulationOptionsSetSeed(options: QraceSimulationOptions | null, seed: bigint): void;

/**
 * Sets how many times the circuit is run. A simulation with no shots is refused.
 */
export declare function simulationOptionsSetShots(options: QraceSimulationOptions | null, shots: bigint): void;

/**
 * Gives how many shots measured each value of the bits, as counts of their own.
 *
 * On success `*counts` is a handle to free with `qrace_counts_free`, which may outlive the
 * result; on failure it is null.
 */
export declare function simulationResultGetCounts(result: QraceSimulationResult | null): QraceCounts;

/**
 * Writes to `*seed` the seed the run used: given again, it gives the same counts again.
 */
export declare function simulationResultGetSeed(result: QraceSimulationResult | null): bigint;

/**
 * Writes to `*shots` how many times the circuit was run.
 */
export declare function simulationResultGetShots(result: QraceSimulationResult | null): bigint;

/**
 * Makes an observable that is the same as another, and apart from it: a gradient or an
 * expectation value may be worked out with one on a thread while the other is used, or freed.
 *
 * On success `*copy` is a handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
 */
export declare function sparsePauliOpCopy(observable: QraceSparsePauliOp | null): QraceSparsePauliOp;

/**
 * Makes the sum of some Pauli strings: `labels[i]` is multiplied by `coefficients[i]`.
 *
 * The strings are as long as one another, of 1 to 10,000 letters. On success `*observable` is a
 * handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
 */
export declare function sparsePauliOpFromList(labels: (string | null)[], coefficients: number[]): QraceSparsePauliOp;

/**
 * Writes to `*term` the Pauli string at `index`, from 0, and its number. They are in the order
 * they were given in.
 */
export declare function sparsePauliOpGetTerm(observable: QraceSparsePauliOp | null, index: number): QracePauliTerm;

/**
 * Writes to `*count` how many Pauli strings the observable is the sum of.
 */
export declare function sparsePauliOpGetTermCount(observable: QraceSparsePauliOp | null): number;

/**
 * Writes to `*num_qubits` how many qubits the observable is on: how many letters each of its
 * strings has.
 */
export declare function sparsePauliOpNumQubits(observable: QraceSparsePauliOp | null): number;

/**
 * Gives the state that the gates of a circuit leave of a state, which stays as it is.
 *
 * On success `*evolved` is a handle to free with `qrace_statevector_free`; on failure it is null. The
 * circuit is on as many qubits as the state, and one that measures or resets a qubit is
 * `QRACE_INVALID_INPUT`.
 */
export declare function statevectorEvolve(statevector: QraceStatevector | null, circuit: QraceQuantumCircuit | null): Promise<QraceStatevector>;

/**
 * Writes to `*value` what a state is expected to measure of an observable: its mean over many
 * shots. An observable that is not on as many qubits as the state is `QRACE_INVALID_INPUT`.
 */
export declare function statevectorExpectationValue(statevector: QraceStatevector | null, observable: QraceSparsePauliOp | null): number;

/**
 * Makes a state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of
 * a 1, and `r` and `l` for those with an `s` after the `h`.
 *
 * On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
 * null.
 */
export declare function statevectorFromLabel(label: string | null): QraceStatevector;

/**
 * Writes to `*amplitude` one amplitude of the state: the one at `index` of the array
 * `qrace_statevector_get_amplitudes` gives.
 *
 * An index past the last amplitude is `QRACE_INVALID_INPUT`.
 */
export declare function statevectorGetAmplitude(statevector: QraceStatevector | null, index: number): QraceComplex;

/**
 * Writes to `*amplitudes` the amplitudes of the state, and to `*amplitude_count` how many
 * there are: 2 to the power of the qubits.
 *
 * The amplitude at an index is that of the value of the qubits whose number the index is,
 * where bit `q` of the number is qubit `q`. The array is the state's, and valid until the
 * state is freed. On a failure neither is written.
 */
export declare function statevectorGetAmplitudes(statevector: QraceStatevector | null): QraceComplex[];

/**
 * Gives how many bytes the amplitudes of the state take, or 0 if it is null.
 *
 * It is for a language whose garbage collector has to be told what a handle holds.
 */
export declare function statevectorGetMemorySize(statevector: QraceStatevector | null): number;

/**
 * Writes to `*probabilities` how likely each value of the qubits is to be measured, and to
 * `*probabilities_count` how many there are: 2 to the power of the qubits.
 *
 * The probability at an index is that of the value whose number the index is, as with
 * `qrace_statevector_get_amplitudes`. The array is the state's, and valid until the state is
 * freed. The first call works it out, and takes half as much memory again as the state does.
 * On a failure neither is written.
 */
export declare function statevectorGetProbabilities(statevector: QraceStatevector | null): Float64Array;

/**
 * Measures some qubits of a state, which stays as it is, or every one if `qubit_count` is 0.
 *
 * `seed` is null, or what the random numbers start from. On success `*measured` is a handle to free
 * with `qrace_measured_state_free`, which says what the qubits were and gives the state after that; on
 * failure it is null.
 */
export declare function statevectorMeasure(statevector: QraceStatevector | null, qubits: number[], seed: bigint | null): Promise<QraceMeasuredState>;

/**
 * Writes to `*num_qubits` how many qubits the state is of.
 */
export declare function statevectorNumQubits(statevector: QraceStatevector | null): number;

/**
 * Measures every qubit of `shots` copies of a state, and counts what they were.
 *
 * `seed` is null, or what the random numbers start from: the same one gives the same counts. On
 * success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
 */
export declare function statevectorSampleCounts(statevector: QraceStatevector | null, shots: bigint, seed: bigint | null): Promise<QraceCounts>;

/**
 * Makes the options an SVG drawing has unless told otherwise: rows of at most 25 columns, in
 * its own size, for a light page.
 *
 * On success `*options` is a handle to free with `qrace_svg_options_free`; on failure it is
 * null.
 */
export declare function svgOptionsNew(): QraceSvgOptions;

/**
 * Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
 * marked with `»` and `«`. A `fold` of -1 is for one row as long as the circuit.
 */
export declare function svgOptionsSetFold(options: QraceSvgOptions | null, fold: number): void;

/**
 * Sets how many times its own size the drawing is shown at: 2 for twice as large. A scale
 * that is not above 0, or is above 1000, is refused.
 */
export declare function svgOptionsSetScale(options: QraceSvgOptions | null, scale: number): void;

/**
 * Sets whether the drawing is for a light page or a dark one.
 */
export declare function svgOptionsSetTheme(options: QraceSvgOptions | null, theme: QraceTheme): void;

/**
 * Sets the most units a row is wide, before the drawing is scaled: a longer one goes on in a row
 * below, as it does after the columns of the fold. A row has one column at least. A width that is
 * not above 0, or is no finite number, is refused.
 */
export declare function svgOptionsSetWidth(options: QraceSvgOptions | null, width: number): void;

/**
 * Makes a device that is the same as another, and apart from it: a circuit may be fitted to one
 * on a thread while the other is used, or freed.
 *
 * On success `*copy` is a handle to free with `qrace_target_free`; on failure it is null.
 */
export declare function targetCopy(target: QraceTarget | null): QraceTarget;

/**
 * Makes the device a device configuration of qrace-control describes, from the text of its JSON or
 * YAML file. Qubits and couplings that are not calibrated are left out.
 *
 * On success `*target` is a handle to free with `qrace_target_free`; on failure it
 * is null.
 */
export declare function targetFromDeviceConfig(text: string | null): QraceTarget;

/**
 * Writes to `*coupling` the coupling at an index.
 */
export declare function targetGetCoupling(target: QraceTarget | null, index: number): QraceCoupling;

/**
 * Writes to `*count` how many couplings the device has.
 */
export declare function targetGetCouplingCount(target: QraceTarget | null): number;

/**
 * Writes to `*qubits` the numbers of the device's qubits, and to `*qubit_count` how many there
 * are. The array is the target's, and valid until the target is freed. On a failure neither is
 * written.
 */
export declare function targetGetQubits(target: QraceTarget | null): number[];

/**
 * Makes a device of `num_qubits` qubits, counted from 0, with these couplings and gates. A gate
 * has its name in `stdgates.inc`, or is `U`. More than 2048 qubits are `QRACE_UNSUPPORTED`.
 *
 * On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
 */
export declare function targetNew(numQubits: number, couplings: QraceCoupling[], basisGates: (string | null)[]): QraceTarget;

/**
 * Fits a circuit to a device: gives one that does the same, but for a phase of the whole state,
 * with the gates of the device only, on qubits it couples.
 *
 * `options` is null, or how it is fitted. On success `*fitted` is a handle to free with
 * `qrace_fitted_circuit_free`; on failure it is null. A circuit the device has no room for is
 * `QRACE_INVALID_INPUT`.
 */
export declare function transpile(circuit: QraceQuantumCircuit | null, target: QraceTarget | null, options: QraceTranspileOptions | null): Promise<QraceFittedCircuit>;

/**
 * Makes the options a circuit is fitted with unless told otherwise: optimization level 2, a
 * layout that is chosen, and a reset of the qubits it uses at its start.
 *
 * On success `*options` is a handle to free with `qrace_transpile_options_free`; on failure it
 * is null.
 */
export declare function transpileOptionsNew(): QraceTranspileOptions;

/**
 * Sets the qubit of the device that each qubit of the circuit starts on. The options take a copy.
 */
export declare function transpileOptionsSetInitialLayout(options: QraceTranspileOptions | null, qubits: number[]): void;

/**
 * Sets how much is done to make the circuit short, from 0 to 3. `qrace_transpile` refuses another
 * level.
 */
export declare function transpileOptionsSetOptimizationLevel(options: QraceTranspileOptions | null, level: number): void;

/**
 * Sets whether the circuit starts by resetting the qubits it uses. A device starts a shot with
 * them as its last one left them.
 */
export declare function transpileOptionsSetShouldResetQubits(options: QraceTranspileOptions | null, shouldResetQubits: boolean): void;
