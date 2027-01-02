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
// Generated from the abi.json of qrace_tuner by qrace-control-bindgen. Do not edit.

/** The version of the library this was generated from. */
export declare const version: string;

/**
 * Something the library keeps. It is freed when it is closed, or when nothing holds it
 * any more; closing it twice is safe, and one that is closed cannot be passed on.
 */
export declare class QraceTunerHandle {
  protected constructor(native: never);
  readonly isClosed: boolean;
  /** Frees it now, or when the calls that are using it have returned. */
  close(): void;
  [Symbol.dispose](): void;
}

/**
 * How the text of a document is written. Defined alike in `qrace_control.h` and `qrace_twin.h`.
 */
export declare const QraceControlFormat: {
  readonly JSON: 0;
  readonly YAML: 1;
  readonly TOML: 2;
};
export type QraceControlFormat = (typeof QraceControlFormat)[keyof typeof QraceControlFormat];

/**
 * Whether a node of a tune is starting or has ended.
 */
export declare const QraceTunerEventKind: {
  readonly STARTED: 0;
  readonly FINISHED: 1;
};
export type QraceTunerEventKind = (typeof QraceTunerEventKind)[keyof typeof QraceTunerEventKind];

/**
 * What a function did: `QRACE_TUNER_OK`, or why it failed, which `qrace_tuner_last_error_message` says.
 */
export declare const QraceTunerStatus: {
  readonly OK: 0;
  /**
   * An instrument could not be reached, or the connection broke.
   */
  readonly CONNECTION_ERROR: 1;
  /**
   * An instrument did not answer in time.
   */
  readonly TIMEOUT: 2;
  /**
   * An instrument answered with something its protocol does not allow.
   */
  readonly PROTOCOL_ERROR: 3;
  /**
   * An instrument reported an error of its own.
   */
  readonly INSTRUMENT_ERROR: 4;
  /**
   * An instrument, or something asked of it, is not supported.
   */
  readonly UNSUPPORTED: 5;
  /**
   * The caller passed a value that cannot be used.
   */
  readonly INVALID_INPUT: 6;
  /**
   * A fault in qrace-tuner itself.
   */
  readonly INTERNAL_ERROR: 7;
  /**
   * The caller stopped what was being done before it was done.
   */
  readonly STOPPED: 8;
  /**
   * A file could not be read or written.
   */
  readonly IO_ERROR: 9;
  /**
   * An analysis could not find what it looks for.
   */
  readonly ANALYSIS_FAILED: 10;
};
export type QraceTunerStatus = (typeof QraceTunerStatus)[keyof typeof QraceTunerStatus];

/**
 * What a node measured: its axes and variables by name, and what it was run with.
 */
export declare class QraceTunerDataset extends QraceTunerHandle {
  private readonly type: 'QraceTunerDataset';
}

/**
 * tergite-tuner's `device_config.toml`, checked.
 */
export declare class QraceTunerDeviceConfig extends QraceTunerHandle {
  private readonly type: 'QraceTunerDeviceConfig';
}

/**
 * The device state, as tergite-tuner's `results.json`: each element's values, and its status per node.
 */
export declare class QraceTunerDeviceState extends QraceTunerHandle {
  private readonly type: 'QraceTunerDeviceState';
}

/**
 * The values an analysis found of one element, by name.
 */
export declare class QraceTunerFits extends QraceTunerHandle {
  private readonly type: 'QraceTunerFits';
}

/**
 * A qblox-scheduler hardware configuration, checked as qrace-control checks it.
 */
export declare class QraceTunerHardwareConfig extends QraceTunerHandle {
  private readonly type: 'QraceTunerHardwareConfig';
}

/**
 * How far a session may go, checked.
 */
export declare class QraceTunerLimits extends QraceTunerHandle {
  private readonly type: 'QraceTunerLimits';
}

/**
 * tergite-tuner's `node_config.toml`, checked.
 */
export declare class QraceTunerNodeConfig extends QraceTunerHandle {
  private readonly type: 'QraceTunerNodeConfig';
}

/**
 * What a node found of each element, and what it measured, from `qrace_tuner_run_node` or a tune.
 */
export declare class QraceTunerRun extends QraceTunerHandle {
  private readonly type: 'QraceTunerRun';
}

/**
 * A calibration session: the device state, and the clusters it opened.
 */
export declare class QraceTunerSession extends QraceTunerHandle {
  private readonly type: 'QraceTunerSession';
}

/**
 * What a session is opened with: the qubits, the configurations, and where the instruments are. It is set up
 * by one thread at a time.
 */
export declare class QraceTunerSessionConfig extends QraceTunerHandle {
  private readonly type: 'QraceTunerSessionConfig';
}

/**
 * tergite-tuner's `spi_config.toml`, checked.
 */
export declare class QraceTunerSpiConfig extends QraceTunerHandle {
  private readonly type: 'QraceTunerSpiConfig';
}

/**
 * A tune of a session, or nodes of it run in order, as it goes from event to event. It is used by one thread at a
 * time.
 */
export declare class QraceTunerTune extends QraceTunerHandle {
  private readonly type: 'QraceTunerTune';
}

/**
 * What a sweep steps through. Its pointers are valid until what holds the dataset is freed.
 */
export interface QraceTunerAxis {
  name?: string;
  values: number[];
  /**
   * Its attributes, a JSON object.
   */
  attributes?: string;
}

/**
 * A node of a tune starting, for its elements, or ending. Its pointers are valid until the tune's next event is
 * asked for.
 */
export interface QraceTunerEvent {
  kind: QraceTunerEventKind;
  node?: string;
  /**
   * The qubits or couplers the node runs for, or ran for.
   */
  elements: (string | null)[];
}

/**
 * A value an analysis found, with its standard error if the fit gives one. `name` is valid until what holds
 * it is freed.
 */
export interface QraceTunerFit {
  name?: string;
  value: number;
  /**
   * The standard error, if `has_error`.
   */
  error: number;
  hasError: boolean;
}

/**
 * One element of a run: `QRACE_TUNER_OK` with a null `message`, or the status and the message of why it is not
 * calibrated. Its pointers are valid until the run is freed.
 */
export interface QraceTunerOutcome {
  element?: string;
  status: QraceTunerStatus;
  message?: string;
}

/**
 * What was measured over the axes it names, in C order, the last axis varying fastest: `length` is the
 * product of their lengths. `imaginary` is null for a real variable. Its pointers are valid until what
 * holds the dataset is freed.
 */
export interface QraceTunerVariable {
  name?: string;
  axes: (string | null)[];
  real: number[];
  imaginary: number[];
  /**
   * Its attributes, a JSON object.
   */
  attributes?: string;
}

/**
 * Analyses a dataset for one element, with no instrument, and gives what it found: fits the caller frees
 * with `qrace_tuner_fits_free`.
 */
export declare function analyse(node: string | null, dataset: QraceTunerDataset | null, element: string | null): Promise<QraceTunerFits>;

/**
 * Writes to `*attributes` what the dataset was run with, a JSON object. It is the dataset's: do not free it.
 */
export declare function datasetGetAttributes(dataset: QraceTunerDataset | null): string | null;

/**
 * Writes to `*axis` the axis at `index`, from 0, in the order of their names.
 */
export declare function datasetGetAxis(dataset: QraceTunerDataset | null, index: number): QraceTunerAxis;

/**
 * Writes to `*count` how many axes the dataset has.
 */
export declare function datasetGetAxisCount(dataset: QraceTunerDataset | null): number;

/**
 * Writes to `*variable` the variable at `index`, from 0, in the order of their names.
 */
export declare function datasetGetVariable(dataset: QraceTunerDataset | null, index: number): QraceTunerVariable;

/**
 * Writes to `*count` how many variables the dataset has.
 */
export declare function datasetGetVariableCount(dataset: QraceTunerDataset | null): number;

/**
 * Reads the dataset recorded in the folder at `path`, as a session with an output writes it. It is the
 * caller's, to free with `qrace_tuner_dataset_free`.
 */
export declare function datasetRead(path: string | null): Promise<QraceTunerDataset>;

/**
 * Reads a device configuration from TOML or JSON text, and checks it.
 *
 * On success `*config` is a handle to free with `qrace_tuner_device_config_free`; on failure it is null.
 * Text that is not a device configuration, or a format it is not read from, is `QRACE_TUNER_INVALID_INPUT`.
 */
export declare function deviceConfigRead(text: string | null, format: QraceControlFormat): QraceTunerDeviceConfig;

/**
 * Writes a device configuration to `*json`, each element with its `all` section under it. Free it with
 * `qrace_tuner_free_string`.
 */
export declare function deviceConfigToJson(config: QraceTunerDeviceConfig | null): string | null;

/**
 * Reads a device state from JSON, as a run's `results.json`, or TOML text, and checks it: its elements'
 * values, and each status `calibrated` or `not_calibrated`. Free it with `qrace_tuner_device_state_free`.
 */
export declare function deviceStateRead(text: string | null, format: QraceControlFormat): QraceTunerDeviceState;

/**
 * Writes a device state to `*toml` as a calibration seed file, `calibration.seed.toml`, which qrace-runner starts from.
 * The couplers are numbered from 0, in the order of their names. Free it with `qrace_tuner_free_string`.
 */
export declare function deviceStateToCalibrationSeed(state: QraceTunerDeviceState | null): string | null;

/**
 * Writes a device state to `*json`, as a run's `results.json`. Free it with `qrace_tuner_free_string`.
 */
export declare function deviceStateToJson(state: QraceTunerDeviceState | null): string | null;

/**
 * Writes to `*fit` the value at `index`, from 0, in the order of their names.
 */
export declare function fitsGet(fits: QraceTunerFits | null, index: number): QraceTunerFit;

/**
 * Writes to `*count` how many values the fits hold.
 */
export declare function fitsGetCount(fits: QraceTunerFits | null): number;

/**
 * The device file of the device as calibrated: OpenPulse that a program includes as `device.inc` to
 * run the calibrated gates through qrace-control. The text is the caller's, to free with
 * `qrace_tuner_free_string`.
 */
export declare function getDeviceFile(session: QraceTunerSession | null): Promise<string | null>;

/**
 * The device state: each element's values, and its status per node, which a later session may start from.
 * It is the caller's, to free with `qrace_tuner_device_state_free`.
 */
export declare function getDeviceState(session: QraceTunerSession | null): Promise<QraceTunerDeviceState>;

/**
 * Reads a hardware configuration from JSON or YAML text, and checks it as qrace-control's
 * `qrace_control_hardware_config_read` does. Free it with `qrace_tuner_hardware_config_free`.
 */
export declare function hardwareConfigRead(text: string | null, format: QraceControlFormat): QraceTunerHardwareConfig;

/**
 * Writes a hardware configuration to `*json`. Free it with `qrace_tuner_free_string`.
 */
export declare function hardwareConfigToJson(config: QraceTunerHardwareConfig | null): string | null;

/**
 * Reads limits from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
 * configuration. Free them with `qrace_tuner_limits_free`.
 */
export declare function limitsRead(text: string | null, format: QraceControlFormat): QraceTunerLimits;

/**
 * Writes limits to `*json`. Free it with `qrace_tuner_free_string`.
 */
export declare function limitsToJson(limits: QraceTunerLimits | null): string | null;

/**
 * Reads a node configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
 * configuration. Free it with `qrace_tuner_node_config_free`.
 */
export declare function nodeConfigRead(text: string | null, format: QraceControlFormat): QraceTunerNodeConfig;

/**
 * Writes a node configuration to `*json`. Free it with `qrace_tuner_free_string`.
 */
export declare function nodeConfigToJson(config: QraceTunerNodeConfig | null): string | null;

/**
 * Opens a session, connecting to each cluster, and to the SPI rack with couplers. The configuration is copied.
 * The session is the caller's, to close with `qrace_tuner_close`.
 */
export declare function open(config: QraceTunerSessionConfig | null): Promise<QraceTunerSession>;

/**
 * Writes to `*outcome` the element at `index`, from 0, in the order of their names, and what the node found
 * of it.
 */
export declare function runGet(run: QraceTunerRun | null, index: number): QraceTunerOutcome;

/**
 * Writes to `*count` how many elements the node ran for.
 */
export declare function runGetCount(run: QraceTunerRun | null): number;

/**
 * What the node measured. The dataset is the caller's, to free with `qrace_tuner_dataset_free`, and may outlive the
 * run.
 */
export declare function runGetDataset(run: QraceTunerRun | null): QraceTunerDataset;

/**
 * What the node found of the element at `index`, from 0. That of an element that is not calibrated is
 * `QRACE_TUNER_INVALID_INPUT`. The fits are the caller's, to free with `qrace_tuner_fits_free`, and may outlive the run.
 */
export declare function runGetFits(run: QraceTunerRun | null, index: number): QraceTunerFits;

/**
 * Writes to `*node` the name of the node that ran. It is valid until the run is freed.
 */
export declare function runGetNode(run: QraceTunerRun | null): string | null;

/**
 * Runs one node for every qubit, or every coupler, calibrated or not, and gives its run: each element's
 * fits or failure, and its dataset. The run is the caller's, to free with `qrace_tuner_run_free`.
 */
export declare function runNode(session: QraceTunerSession | null, node: string | null): Promise<QraceTunerRun>;

/**
 * Says at which address a cluster of the hardware configuration is, `HOST` or `HOST:PORT`.
 */
export declare function sessionConfigAddCluster(config: QraceTunerSessionConfig | null, name: string | null, address: string | null): void;

/**
 * Sets the nodes that `node` runs after, in place of those it runs after in the graph.
 */
export declare function sessionConfigAddDependency(config: QraceTunerSessionConfig | null, node: string | null, nodes: (string | null)[]): void;

/**
 * Makes the configuration of a session for these qubits, numbered from 0 in this order in the device file.
 * The address of each cluster of the hardware configuration is still to be added. The documents are copied:
 * they may be freed once it returns. Free it with `qrace_tuner_session_config_free`.
 */
export declare function sessionConfigNew(qubits: (string | null)[], deviceConfig: QraceTunerDeviceConfig | null, hardwareConfig: QraceTunerHardwareConfig | null): QraceTunerSessionConfig;

/**
 * Sets the couplers to tune, each of two of the qubits. They need `qrace_tuner_session_config_set_spi`.
 */
export declare function sessionConfigSetCouplers(config: QraceTunerSessionConfig | null, couplers: (string | null)[]): void;

/**
 * Sets how far the session may go: what is beyond a limit fails its node before it is played or set.
 */
export declare function sessionConfigSetLimits(config: QraceTunerSessionConfig | null, limits: QraceTunerLimits | null): void;

/**
 * Sets how each node is run, in place of the defaults.
 */
export declare function sessionConfigSetNodeConfig(config: QraceTunerSessionConfig | null, nodeConfig: QraceTunerNodeConfig | null): void;

/**
 * Sets the folder that what the session measures and finds is written to. Nothing is written without one.
 */
export declare function sessionConfigSetOutput(config: QraceTunerSessionConfig | null, output: string | null): void;

/**
 * Sets where the couplers' currents come from: which DAC biases each, and the port of the SPI rack, a serial
 * port or `socket://HOST:PORT`.
 */
export declare function sessionConfigSetSpi(config: QraceTunerSessionConfig | null, spiConfig: QraceTunerSpiConfig | null, spiPort: string | null): void;

/**
 * Sets what an earlier session found, laid over the device configuration.
 */
export declare function sessionConfigSetStart(config: QraceTunerSessionConfig | null, start: QraceTunerDeviceState | null): void;

/**
 * Sets how long a cluster may take to answer, and to run a program beyond how long it plays: 60,000 ms if
 * this is not called.
 */
export declare function sessionConfigSetTimeout(config: QraceTunerSessionConfig | null, timeoutMs: bigint): void;

/**
 * Reads an SPI configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
 * configuration: each DAC's module, number, ramp and limit, in their ranges. Free it with
 * `qrace_tuner_spi_config_free`.
 */
export declare function spiConfigRead(text: string | null, format: QraceControlFormat): QraceTunerSpiConfig;

/**
 * Writes an SPI configuration to `*json`, each DAC with its ramp and limit. Free it with
 * `qrace_tuner_free_string`.
 */
export declare function spiConfigToJson(config: QraceTunerSpiConfig | null): string | null;

/**
 * Starts running these nodes, in the order given, each for every qubit or coupler, calibrated or not, whatever they
 * depend on; one that fails a node is not run for the nodes after it. The tune is as `qrace_tuner_start_tune`'s.
 */
export declare function startNodes(session: QraceTunerSession | null, nodes: (string | null)[]): Promise<QraceTunerTune>;

/**
 * Starts running `target` and the nodes it depends on, for each element not yet calibrated for them. Go through it
 * with `qrace_tuner_tune_advance`: a node runs only as it is called again after the node's start. Until the tune is at
 * its end or is freed, the session refuses other calls but `qrace_tuner_stop`. The tune is the
 * caller's, to free with `qrace_tuner_tune_free`.
 */
export declare function startTune(session: QraceTunerSession | null, target: string | null): Promise<QraceTunerTune>;

/**
 * Asks the session's tune to stop before its next node, and a coupler node, of a tune or of
 * `qrace_tuner_run_node`, before its next current: the call that runs it then returns `QRACE_TUNER_STOPPED`, and the
 * couplers' currents are put back. It may be called from any thread. While neither runs, it does nothing. Null is
 * ignored.
 */
export declare function stop(session: QraceTunerSession | null): void;

/**
 * Goes on to the next event of a tune, and waits for it: until a node starts, or until it has run. `*has_event` is
 * false once every node has run. What ends a tune early, such as `qrace_tuner_stop` or a lost connection, is the
 * status of the call that would have given the event after it.
 */
export declare function tuneAdvance(tune: QraceTunerTune | null): Promise<boolean>;

/**
 * Ends a tune before its last event: stops it, as `qrace_tuner_stop` does, and waits until the node in hand has run.
 * The tune is then at no event, and the session takes other calls. A tune at its end is left as it is.
 */
export declare function tuneEnd(tune: QraceTunerTune | null): Promise<void>;

/**
 * Writes to `*event` the event a tune is at. A tune is at none before `qrace_tuner_tune_advance` gives the first and
 * after the last, which is `QRACE_TUNER_INVALID_INPUT`.
 */
export declare function tuneGetEvent(tune: QraceTunerTune | null): QraceTunerEvent;

/**
 * What the node found and measured whose end a tune is at. At the start of one it is `QRACE_TUNER_INVALID_INPUT`. The
 * run is the caller's, to free with `qrace_tuner_run_free`, and may outlive the tune.
 */
export declare function tuneGetRun(tune: QraceTunerTune | null): QraceTunerRun;
