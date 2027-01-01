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
// Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

/** The version of the library this was generated from. */
export declare const version: string;

/**
 * The most modules an SPI rack holds: they are at the addresses 1 to 15.
 */
export declare const SPI_MAX_MODULES: 15;

/**
 * Something the library keeps. It is freed when it is closed, or when nothing holds it
 * any more; closing it twice is safe, and one that is closed cannot be passed on.
 */
export declare class QraceControlHandle {
  protected constructor(native: never);
  readonly isClosed: boolean;
  /** Frees it now, or when the calls that are using it have returned. */
  close(): void;
  [Symbol.dispose](): void;
}

/**
 * How an acquisition was made.
 */
export declare const QraceControlAcquisitionProtocol: {
  readonly SSB_INTEGRATION_COMPLEX: 0;
  readonly NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION: 1;
  readonly THRESHOLDED_IQ_INTEGRATION: 2;
  readonly TRACE: 3;
  readonly TRIGGER_COUNT: 4;
  readonly THRESHOLDED_TRIGGER_COUNT: 5;
  readonly TIMETAG: 6;
  readonly TIMETAG_TRACE: 7;
};
export type QraceControlAcquisitionProtocol = (typeof QraceControlAcquisitionProtocol)[keyof typeof QraceControlAcquisitionProtocol];

/**
 * What repeating the schedule did to an acquisition.
 */
export declare const QraceControlBinMode: {
  readonly AVERAGE: 0;
  readonly APPEND: 1;
  readonly DISTRIBUTION: 2;
};
export type QraceControlBinMode = (typeof QraceControlBinMode)[keyof typeof QraceControlBinMode];

/**
 * How the text of a document is written. Defined alike in `qrace_twin.h`.
 */
export declare const QraceControlFormat: {
  readonly JSON: 0;
  readonly YAML: 1;
  readonly TOML: 2;
};
export type QraceControlFormat = (typeof QraceControlFormat)[keyof typeof QraceControlFormat];

/**
 * A gate that is no more than its qubits, for `qrace_control_operation_gate`.
 */
export declare const QraceControlGate: {
  /**
   * On one qubit, as each up to `QRACE_CONTROL_GATE_T_DAGGER`.
   */
  readonly X: 1;
  readonly Y: 2;
  readonly X90: 3;
  readonly Y90: 4;
  readonly Z: 5;
  readonly Z90: 6;
  readonly S: 7;
  readonly S_DAGGER: 8;
  readonly T: 9;
  readonly T_DAGGER: 10;
  /**
   * On one qubit or more, as `QRACE_CONTROL_GATE_RESET`.
   */
  readonly H: 11;
  /**
   * Waits for the qubits to relax.
   */
  readonly RESET: 12;
  /**
   * On a control and a target qubit, in that order, as `QRACE_CONTROL_GATE_CNOT`.
   */
  readonly CZ: 13;
  readonly CNOT: 14;
};
export type QraceControlGate = (typeof QraceControlGate)[keyof typeof QraceControlGate];

/**
 * How a numerical pulse's samples become samples on the instrument's time grid. 0 is
 * `QRACE_CONTROL_INTERPOLATION_LINEAR`.
 */
export declare const QraceControlInterpolation: {
  readonly LINEAR: 1;
  readonly NEAREST: 2;
  readonly ZERO: 3;
  readonly SLINEAR: 4;
  readonly QUADRATIC: 5;
  readonly CUBIC: 6;
};
export type QraceControlInterpolation = (typeof QraceControlInterpolation)[keyof typeof QraceControlInterpolation];

/**
 * How a loop is run. 0 is the default, which writes it out unless it is told otherwise.
 */
export declare const QraceControlLoopStrategy: {
  /**
   * The instrument runs the loop: its program has the body once.
   */
  readonly REALTIME: 1;
  /**
   * The body is written out in the timed schedule, pass after pass.
   */
  readonly UNROLLED: 2;
};
export type QraceControlLoopStrategy = (typeof QraceControlLoopStrategy)[keyof typeof QraceControlLoopStrategy];

/**
 * A setting of a module that is one number. The index says which output, input or oscillator.
 */
export declare const QraceControlModuleParameter: {
  /**
   * Decibels, a whole even number. RF modules only.
   */
  readonly OUTPUT_ATTENUATION: 1;
  /**
   * Decibels, a whole even number. RF readout modules only.
   */
  readonly INPUT_ATTENUATION: 2;
  /**
   * Decibels, a whole number. Baseband readout modules only.
   */
  readonly INPUT_GAIN: 3;
  /**
   * Volts, on a baseband module's output.
   */
  readonly DAC_OFFSET: 4;
  /**
   * Millivolts, on one path of an RF module's output: index 0 and 1 are output 0.
   */
  readonly OUTPUT_AMPLIFIER_OFFSET: 5;
  /**
   * Volts, on a readout module's input.
   */
  readonly INPUT_OFFSET: 6;
  /**
   * Hertz, a whole number. RF modules only. A control module has oscillator 0 for output 0
   * and 1 for output 1; a readout module has only oscillator 1.
   */
  readonly LO_FREQUENCY: 7;
  /**
   * 1 if the local oscillator is on, else 0. RF modules only.
   */
  readonly LO_ENABLED: 8;
};
export type QraceControlModuleParameter = (typeof QraceControlModuleParameter)[keyof typeof QraceControlModuleParameter];

/**
 * The type an `output` is declared with, or the type of its elements.
 */
export declare const QraceControlOutputType: {
  readonly BOOL: 0;
  readonly INT: 1;
  readonly UINT: 2;
  readonly FLOAT: 3;
  /**
   * In radians.
   */
  readonly ANGLE: 4;
  readonly BIT: 5;
};
export type QraceControlOutputType = (typeof QraceControlOutputType)[keyof typeof QraceControlOutputType];

/**
 * What a device override is.
 */
export declare const QraceControlOverrideKind: {
  /**
   * `number`.
   */
  readonly NUMBER: 1;
  /**
   * `text`.
   */
  readonly TEXT: 2;
  /**
   * `flag`.
   */
  readonly FLAG: 3;
};
export type QraceControlOverrideKind = (typeof QraceControlOverrideKind)[keyof typeof QraceControlOverrideKind];

/**
 * A point of an operation that another is placed against. 0 is the default.
 */
export declare const QraceControlReferencePoint: {
  readonly START: 1;
  readonly CENTER: 2;
  readonly END: 3;
};
export type QraceControlReferencePoint = (typeof QraceControlReferencePoint)[keyof typeof QraceControlReferencePoint];

/**
 * Where a sequencer is in a run.
 */
export declare const QraceControlSequencerStates: {
  readonly IDLE: 0;
  readonly ARMED: 1;
  readonly RUNNING: 2;
  /**
   * The program has ended; the real-time part is still finishing.
   */
  readonly Q1_STOPPED: 3;
  readonly STOPPED: 4;
};
export type QraceControlSequencerStates = (typeof QraceControlSequencerStates)[keyof typeof QraceControlSequencerStates];

/**
 * How bad a sequencer's flags are.
 */
export declare const QraceControlSequencerStatuses: {
  readonly OKAY: 0;
  readonly WARNING: 1;
  readonly ERROR: 2;
};
export type QraceControlSequencerStatuses = (typeof QraceControlSequencerStatuses)[keyof typeof QraceControlSequencerStatuses];

/**
 * The range of a DAC. Its 18 bits are spread over the span, so a narrower span has finer
 * steps.
 */
export declare const QraceControlSpan: {
  /**
   * 0 to 50 mA, on an S4g.
   */
  readonly SPAN_MAX_UNI: 0;
  /**
   * -50 to 50 mA, on an S4g.
   */
  readonly SPAN_MAX_BI: 1;
  /**
   * -25 to 25 mA, on an S4g.
   */
  readonly SPAN_MIN_BI: 2;
  /**
   * 0 to 4 V, on a D5a.
   */
  readonly SPAN_4V_UNI: 3;
  /**
   * -4 to 4 V, on a D5a.
   */
  readonly SPAN_4V_BI: 4;
  /**
   * 0 to 8 V, on a D5a.
   */
  readonly SPAN_8V_UNI: 5;
  /**
   * -8 to 8 V, on a D5a.
   */
  readonly SPAN_8V_BI: 6;
  /**
   * -2 to 2 V, on a D5a.
   */
  readonly SPAN_2V_BI: 7;
};
export type QraceControlSpan = (typeof QraceControlSpan)[keyof typeof QraceControlSpan];

/**
 * The type of a module of an SPI rack.
 */
export declare const QraceControlSpiModuleType: {
  /**
   * Four current sources.
   */
  readonly S4G: 0;
  /**
   * Sixteen voltage sources.
   */
  readonly D5A: 1;
};
export type QraceControlSpiModuleType = (typeof QraceControlSpiModuleType)[keyof typeof QraceControlSpiModuleType];

/**
 * What a call came to. Anything but `QRACE_CONTROL_OK` is a failure.
 */
export declare const QraceControlStatus: {
  readonly OK: 0;
  /**
   * The instrument could not be reached, or the connection broke.
   */
  readonly CONNECTION_ERROR: 1;
  /**
   * The instrument did not answer in time.
   */
  readonly TIMEOUT: 2;
  /**
   * The instrument answered with something its protocol does not allow.
   */
  readonly PROTOCOL_ERROR: 3;
  /**
   * The instrument reported an error of its own.
   */
  readonly INSTRUMENT_ERROR: 4;
  /**
   * The instrument, or something asked of it, is not supported.
   */
  readonly UNSUPPORTED: 5;
  /**
   * The caller passed a value that cannot be used.
   */
  readonly INVALID_INPUT: 6;
  /**
   * A fault in qrace-control itself.
   */
  readonly INTERNAL_ERROR: 7;
  /**
   * The caller stopped what was being done before it was done.
   */
  readonly STOPPED: 8;
};
export type QraceControlStatus = (typeof QraceControlStatus)[keyof typeof QraceControlStatus];

/**
 * What the time of a time tag is counted from. 0 is `QRACE_CONTROL_TIME_REF_START`.
 */
export declare const QraceControlTimeRef: {
  readonly START: 1;
  readonly END: 2;
  readonly FIRST: 3;
  readonly TIMESTAMP: 4;
  /**
   * The first trigger on `time_ref_port`.
   */
  readonly PORT: 5;
};
export type QraceControlTimeRef = (typeof QraceControlTimeRef)[keyof typeof QraceControlTimeRef];

/**
 * The trigger of a window whose time a time tag is. 0 is `QRACE_CONTROL_TIME_SOURCE_FIRST`.
 */
export declare const QraceControlTimeSource: {
  readonly FIRST: 1;
  readonly SECOND: 2;
  readonly LAST: 3;
};
export type QraceControlTimeSource = (typeof QraceControlTimeSource)[keyof typeof QraceControlTimeSource];

/**
 * The counts of triggers a thresholded count is 1 for. 0 is
 * `QRACE_CONTROL_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO`.
 */
export declare const QraceControlTriggerCondition: {
  readonly LESS_THAN: 1;
  readonly GREATER_THAN_EQUAL_TO: 2;
};
export type QraceControlTriggerCondition = (typeof QraceControlTriggerCondition)[keyof typeof QraceControlTriggerCondition];

/**
 * Which of the measurements a conditional operation is on came to 1 for it to be done. 0 is
 * `QRACE_CONTROL_TRIGGER_OPERATOR_OR`.
 */
export declare const QraceControlTriggerOperator: {
  readonly OR: 1;
  readonly NOR: 2;
  readonly AND: 3;
  readonly NAND: 4;
  readonly XOR: 5;
  readonly XNOR: 6;
};
export type QraceControlTriggerOperator = (typeof QraceControlTriggerOperator)[keyof typeof QraceControlTriggerOperator];

/**
 * Which arrays of a `QraceControlAcquisitionResult` hold its values.
 */
export declare const QraceControlValuesKind: {
  /**
   * Points in the IQ plane: `values` is I and `imaginary` is Q.
   */
  readonly IQ: 0;
  /**
   * 0 or 1 per value, or the fraction that were 1: `values`.
   */
  readonly THRESHOLDED: 1;
  /**
   * Counts of triggers: `values`.
   */
  readonly COUNTS: 2;
  /**
   * How many repetitions had each count of triggers: `counts` and `occurrences`.
   */
  readonly DISTRIBUTION: 3;
  /**
   * Times of time tags, in nanoseconds: `values`.
   */
  readonly TIMES: 4;
  /**
   * The times of the triggers of each window, in nanoseconds, one after the other in
   * `values`: window `k` ends before `trace_ends[k]`.
   */
  readonly TIME_TRACES: 5;
};
export type QraceControlValuesKind = (typeof QraceControlValuesKind)[keyof typeof QraceControlValuesKind];

/**
 * What a sequencer acquired, by name, from `qrace_control_qblox_get_acquisitions`.
 */
export declare class QraceControlAcquisitions extends QraceControlHandle {
  private readonly type: 'QraceControlAcquisitions';
}

/**
 * A channel map a cluster answered with, from `qrace_control_qblox_get_channel_map`.
 */
export declare class QraceControlChannels extends QraceControlHandle {
  private readonly type: 'QraceControlChannels';
}

/**
 * What one cluster runs.
 */
export declare class QraceControlClusterInstructions extends QraceControlHandle {
  private readonly type: 'QraceControlClusterInstructions';
}

/**
 * The instructions of each cluster, by name, and the settings of the instruments outside them.
 */
export declare class QraceControlCompiledInstructions extends QraceControlHandle {
  private readonly type: 'QraceControlCompiledInstructions';
}

/**
 * What an OpenQASM 3 program is given when it is converted: the values of its inputs, the files
 * it includes, how long `1dt` is and the device whose gates are timed.
 */
export declare class QraceControlConversionOptions extends QraceControlHandle {
  private readonly type: 'QraceControlConversionOptions';
}

/**
 * A qblox-scheduler device configuration, checked.
 */
export declare class QraceControlDeviceConfig extends QraceControlHandle {
  private readonly type: 'QraceControlDeviceConfig';
}

/**
 * A qblox-scheduler hardware configuration, checked.
 */
export declare class QraceControlHardwareConfig extends QraceControlHandle {
  private readonly type: 'QraceControlHardwareConfig';
}

/**
 * The numbers `qrace_control_qblox_join_bits` made.
 */
export declare class QraceControlNumbers extends QraceControlHandle {
  private readonly type: 'QraceControlNumbers';
}

/**
 * An operation of a schedule, checked.
 */
export declare class QraceControlOperation extends QraceControlHandle {
  private readonly type: 'QraceControlOperation';
}

/**
 * The outputs of a program, by name, from `qrace_control_compute_outputs`.
 */
export declare class QraceControlOutputs extends QraceControlHandle {
  private readonly type: 'QraceControlOutputs';
}

/**
 * An open connection to a Qblox cluster. Use it from one thread at a time.
 */
export declare class QraceControlQbloxCluster extends QraceControlHandle {
  private readonly type: 'QraceControlQbloxCluster';
}

/**
 * What stops the ramps of an SPI rack, and tells whether one is under way. It may be used
 * from any thread, also while another uses the rack, and after the rack is closed.
 */
export declare class QraceControlRampControl extends QraceControlHandle {
  private readonly type: 'QraceControlRampControl';
}

/**
 * What a run measured, by acquisition label, from `qrace_control_qblox_get_results`.
 */
export declare class QraceControlResults extends QraceControlHandle {
  private readonly type: 'QraceControlResults';
}

/**
 * What stops the run of a cluster. It may be used from any thread, also while another uses the
 * cluster, and after the cluster is closed.
 */
export declare class QraceControlRunControl extends QraceControlHandle {
  private readonly type: 'QraceControlRunControl';
}

/**
 * A schedule of gates and pulse-level operations, checked.
 */
export declare class QraceControlSchedule extends QraceControlHandle {
  private readonly type: 'QraceControlSchedule';
}

/**
 * A schedule being built: operations are added to it one by one.
 */
export declare class QraceControlScheduleBuilder extends QraceControlHandle {
  private readonly type: 'QraceControlScheduleBuilder';
}

/**
 * What one sequencer runs, checked.
 */
export declare class QraceControlSequence extends QraceControlHandle {
  private readonly type: 'QraceControlSequence';
}

/**
 * What a sequencer answered, from `qrace_control_qblox_get_sequencer_status`.
 */
export declare class QraceControlSequencerReport extends QraceControlHandle {
  private readonly type: 'QraceControlSequencerReport';
}

/**
 * An open connection to an SPI rack. It is used by one thread at a time.
 */
export declare class QraceControlSpiRack extends QraceControlHandle {
  private readonly type: 'QraceControlSpiRack';
}

/**
 * A schedule whose operations each have a time, checked.
 */
export declare class QraceControlTimedSchedule extends QraceControlHandle {
  private readonly type: 'QraceControlTimedSchedule';
}

/**
 * One named acquisition of a sequencer, in the layout qblox-instruments returns. Its pointers are
 * into a `QraceControlAcquisitions`, and valid until that is freed; an empty array is null, with a length
 * of 0. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0.
 */
export interface QraceControlAcquisition {
  /**
   * Zero-terminated.
   */
  name?: string;
  index: number;
  scopePath0: QraceControlScopePath;
  scopePath1: QraceControlScopePath;
  /**
   * The integrated input of each path, one value per bin.
   */
  integrationPath0: number[];
  integrationPath1: number[];
  threshold: number[];
  avgCnt: number[];
}

/**
 * What one acquisition label measured. Its pointers are into a `QraceControlResults`, and valid until
 * that is freed; those of arrays a kind of values does not use are null, with a length of 0. A
 * value nothing was acquired for is NaN.
 */
export interface QraceControlAcquisitionResult {
  /**
   * The acquisition label, zero-terminated.
   */
  label?: string;
  protocol: QraceControlAcquisitionProtocol;
  binMode: QraceControlBinMode;
  /**
   * How many repetitions the values hold: 1 if they were averaged into one.
   */
  repetitions: number;
  kind: QraceControlValuesKind;
  /**
   * The values, or the I of points in the IQ plane.
   */
  values: number[];
  /**
   * The Q of points in the IQ plane, as many as `values`.
   */
  imaginary: number[];
  /**
   * Of a distribution: each count of triggers, and how many repetitions had it.
   */
  counts: number[];
  occurrences: number[];
  /**
   * Of time traces: where each window's times end in `values`.
   */
  traceEnds: number[];
}

/**
 * Room for what a program acquires, by name.
 */
export interface QraceControlAcquisitionSpec {
  /**
   * Zero-terminated.
   */
  name?: string;
  numBins: number;
  /**
   * The number the program refers to it by, or null for the cluster to pick one.
   */
  index?: number;
}

/**
 * The outputs, or the inputs, a sequencer's paths are connected to: those of path 0 (I) and
 * those of path 1 (Q). A list of none may be null, with a length of 0.
 */
export interface QraceControlChannelMap {
  path0: number[];
  path1: number[];
}

/**
 * A complex number.
 */
export interface QraceControlComplex {
  re: number;
  im: number;
}

/**
 * A value that replaces the device configuration's for one gate, by qblox-scheduler's name,
 * such as `amp180`. `kind`, a `QraceControlOverrideKind`, says which of the values it is.
 */
export interface QraceControlDeviceOverride {
  /**
   * Zero-terminated.
   */
  name?: string;
  kind: number;
  number: number;
  /**
   * Zero-terminated, or null if `kind` is not `QRACE_CONTROL_OVERRIDE_TEXT`.
   */
  text?: string;
  flag: boolean;
}

/**
 * A cluster's answer to `*IDN?`. Its strings are the cluster handle's, valid until it is closed.
 */
export interface QraceControlIdentity {
  manufacturer?: string;
  model?: string;
  /**
   * Null if the cluster did not report it.
   */
  serial?: string;
  /**
   * Null if the cluster did not report it.
   */
  firmwareVersion?: string;
  /**
   * The version of the SCPI command set the firmware speaks.
   */
  scpiMajor: number;
  scpiMinor: number;
}

/**
 * A module in one of a cluster's slots.
 */
export interface QraceControlModule {
  slot: number;
  /**
   * As the cluster names it, e.g. `cluster_qcm`; the cluster handle's, valid until it is closed.
   */
  model?: string;
  isRf: boolean;
}

/**
 * What one `output` is in each repetition. Its pointers are into a `QraceControlOutputs`, and valid
 * until that is freed.
 */
export interface QraceControlOutput {
  /**
   * The name of the variable, zero-terminated.
   */
  name?: string;
  outputType: QraceControlOutputType;
  /**
   * The width in bits an int or a uint is declared with; 0 if none.
   */
  width: number;
  /**
   * None for one value; the size of a register of bits, or the dimensions of an array.
   */
  shape: number[];
  /**
   * The values repetition by repetition, elements in the order of their indexes, the last
   * changing first. One of these is set, by the type: `bools` for bool and bit, `integers`
   * for int and uint, `floats` for float and angle. The others are null.
   */
  bools: boolean[];
  integers: bigint[];
  floats: number[];
}

/**
 * Where an operation goes: `rel_time` seconds from the point `ref_pt` of the operation
 * labelled `ref_op` to its own point `ref_pt_new`. All zero and null, it starts when the one
 * before it ends, or at the start of the schedule for the first.
 */
export interface QraceControlPlacement {
  /**
   * The name others refer to it by, or null.
   */
  label?: string;
  relTime: number;
  /**
   * The label of the operation it is placed against, or null for the one before it.
   */
  refOp?: string;
  /**
   * A `QraceControlReferencePoint`, or 0 for the end.
   */
  refPt: number;
  /**
   * A `QraceControlReferencePoint`, or 0 for the start.
   */
  refPtNew: number;
}

/**
 * The raw input of one path: samples between -1 and 1, averaged over `avg_cnt` traces.
 */
export interface QraceControlScopePath {
  data: number[];
  isOutOfRange: boolean;
  avgCnt: number;
}

/**
 * A sequencer's status. Its pointers are into a `QraceControlSequencerReport`, and valid until that is
 * freed; a list of no flags is null, with a count of 0.
 */
export interface QraceControlSequencerStatus {
  status: QraceControlSequencerStatuses;
  state: QraceControlSequencerStates;
  /**
   * Zero on firmware that reports none.
   */
  exitCode: number;
  infoFlags: (string | null)[];
  warnFlags: (string | null)[];
  errFlags: (string | null)[];
  /**
   * Zero-terminated, and empty if there is nothing in it.
   */
  log?: string;
}

/**
 * A module that was added to an SPI rack, at its address.
 */
export interface QraceControlSpiModule {
  address: number;
  moduleType: QraceControlSpiModuleType;
}

/**
 * The modules that were added to an SPI rack: the first `count` of `modules`, in the order of
 * their addresses.
 */
export interface QraceControlSpiModules {
  modules: QraceControlSpiModule[];
}

/**
 * One more place an operation may go: as `QraceControlPlacement`, from the operation labelled
 * `ref_schedulable`, or from the start of the schedule if it is null. The operation starts at
 * the latest of its places.
 */
export interface QraceControlTimingConstraint {
  relTime: number;
  refSchedulable?: string;
  refPt: number;
  refPtNew: number;
}

/**
 * A waveform or a weight of a sequence, by name.
 */
export interface QraceControlWaveform {
  /**
   * Zero-terminated.
   */
  name?: string;
  /**
   * The samples, each between -1 and 1; null if `length` is 0.
   */
  data: number[];
  /**
   * The number the program refers to it by, or null for the cluster to pick one.
   */
  index?: number;
}

/**
 * Writes to `*acquisition` the acquisition at `index`, from 0, in the order of the names as
 * strings. Its pointers are valid until the acquisitions are freed.
 */
export declare function acquisitionsGet(acquisitions: QraceControlAcquisitions | null, index: number): QraceControlAcquisition;

/**
 * Writes to `*count` how many acquisitions there are.
 */
export declare function acquisitionsGetCount(acquisitions: QraceControlAcquisitions | null): number;

/**
 * Writes to `*map` the channel map a handle holds. Its pointers are valid until the handle is
 * freed.
 */
export declare function channelsGet(channels: QraceControlChannels | null): QraceControlChannelMap;

/**
 * Reads one cluster's instructions from JSON, as `qrace_control_cluster_instructions_to_json` writes them.
 * An attribute they do not have, or one of the wrong type, is `QRACE_CONTROL_INVALID_INPUT`. Free them with
 * `qrace_control_cluster_instructions_free`.
 */
export declare function clusterInstructionsRead(text: string | null, format: QraceControlFormat): QraceControlClusterInstructions;

/**
 * Writes one cluster's instructions to `*json`. Free it with `qrace_control_free_string`.
 */
export declare function clusterInstructionsToJson(instructions: QraceControlClusterInstructions | null): string | null;

/**
 * Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.
 *
 * `options` is null, or as for `qrace_control_convert_to_schedule`. On success `*compiled` is a handle to
 * free with `qrace_control_compiled_instructions_free`; on failure it is null.
 */
export declare function compile(qasm: string | null, device: QraceControlDeviceConfig | null, hardware: QraceControlHardwareConfig | null, repetitions: number, options: QraceControlConversionOptions | null): Promise<QraceControlCompiledInstructions>;

/**
 * Compiles a schedule of gates and pulse-level operations to a timed schedule, which
 * `qrace_control_qblox_compile` takes.
 *
 * On success `*timed` is a handle to free with `qrace_control_timed_schedule_free`; on failure it is null.
 */
export declare function compileToDevice(schedule: QraceControlSchedule | null, device: QraceControlDeviceConfig | null): Promise<QraceControlTimedSchedule>;

/**
 * Writes to `*instructions` a handle of the instructions of the cluster `name`, which
 * `qrace_control_qblox_prepare` takes. Free it with `qrace_control_cluster_instructions_free`. Fails with
 * `QRACE_CONTROL_INVALID_INPUT`, and writes null, if no such cluster was compiled for.
 */
export declare function compiledInstructionsGetCluster(compiled: QraceControlCompiledInstructions | null, name: string | null): QraceControlClusterInstructions;

/**
 * Writes the setting at `index`, from 0, of the local oscillators outside the clusters: to
 * `*name` what is set, `lo0.frequency`, in hertz, or `lo0.power`, and to `*value` what to set it
 * to. The string is valid until the instructions are freed.
 */
export declare function compiledInstructionsGetGeneric(compiled: QraceControlCompiledInstructions | null, index: number): { name?: string; value: number };

/**
 * Writes to `*count` how many settings there are of the local oscillators outside the clusters.
 */
export declare function compiledInstructionsGetGenericCount(compiled: QraceControlCompiledInstructions | null): number;

/**
 * Writes to `*name` the name of the cluster at `index`, from 0, which
 * `qrace_control_compiled_instructions_get_cluster` takes. The string is valid until the instructions are
 * freed.
 */
export declare function compiledInstructionsGetName(compiled: QraceControlCompiledInstructions | null, index: number): string | null;

/**
 * Writes to `*count` how many clusters were compiled for.
 */
export declare function compiledInstructionsGetNameCount(compiled: QraceControlCompiledInstructions | null): number;

/**
 * Writes compiled instructions to `*json`: an object from cluster name to that cluster's
 * instructions, and beside them, under `generic`, what to set the local oscillators outside the
 * clusters to, if any. Free it with `qrace_control_free_string`.
 */
export declare function compiledInstructionsToJson(compiled: QraceControlCompiledInstructions | null): string | null;

/**
 * Works out the `output` variables of an OpenQASM 3 program from what a run of it measured.
 *
 * `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
 * them, of all the clusters that ran the program; `repetitions` is what it was compiled for,
 * and `options` is null or those it was compiled with. On success `*outputs` is a handle to
 * free with `qrace_control_outputs_free`; on failure it is null.
 */
export declare function computeOutputs(qasm: string | null, options: QraceControlConversionOptions | null, results: QraceControlAcquisitionResult[], repetitions: number): Promise<QraceControlOutputs>;

/**
 * Gives an `input` of the program that is a `bool`, or an array of them.
 *
 * With no dimensions, `dimension_count` 0, the input is the one value of `values`. Else it is an
 * array of those dimensions, each at least 1, whose values are given one after the other, the
 * last dimension varying fastest, and `count` of them is the product of the dimensions. A name
 * that was given before is `QRACE_CONTROL_INVALID_INPUT`.
 */
export declare function conversionOptionsAddBools(options: QraceControlConversionOptions | null, name: string | null, values: boolean[], dimensions: number[]): void;

/**
 * Gives an `input` of the program that is a number, a duration in seconds among them, or an
 * array of them, as `qrace_control_conversion_options_add_bools` does a `bool`. A value that is not finite
 * is `QRACE_CONTROL_INVALID_INPUT`.
 */
export declare function conversionOptionsAddFloats(options: QraceControlConversionOptions | null, name: string | null, values: number[], dimensions: number[]): void;

/**
 * Gives the text of a file the program includes, by the name it is included as. A name that was
 * given before is `QRACE_CONTROL_INVALID_INPUT`.
 */
export declare function conversionOptionsAddInclude(options: QraceControlConversionOptions | null, name: string | null, text: string | null): void;

/**
 * Gives an `input` of the program that is a whole number, or an array of them, as
 * `qrace_control_conversion_options_add_bools` does a `bool`.
 */
export declare function conversionOptionsAddIntegers(options: QraceControlConversionOptions | null, name: string | null, values: bigint[], dimensions: number[]): void;

/**
 * Makes conversion options with nothing in them, to be given what a program takes with the
 * functions below. On success `*options` is a handle to free with `qrace_control_conversion_options_free`;
 * on failure it is null.
 */
export declare function conversionOptionsNew(): QraceControlConversionOptions;

/**
 * Gives the device the program is for, which says how long its gates take: a `durationof` or a
 * `stretch` of them needs it, to be converted or to have its outputs worked out. `qrace_control_compile`
 * uses the device it compiles for, whatever is given here. The options keep a copy.
 */
export declare function conversionOptionsSetDevice(options: QraceControlConversionOptions | null, device: QraceControlDeviceConfig | null): void;

/**
 * Says how a `for` over a range is converted whose passes differ only in what a loop of the
 * instrument can step: `strategy` is a `QraceControlLoopStrategy`. It is such a loop unless the
 * strategy is `QRACE_CONTROL_LOOP_STRATEGY_UNROLLED`, which writes every loop out, pass after pass.
 */
export declare function conversionOptionsSetLoopStrategy(options: QraceControlConversionOptions | null, strategy: number): void;

/**
 * Sets the most operations the schedule may have; a program that needs more is
 * `QRACE_CONTROL_STATUS_UNSUPPORTED`.
 */
export declare function conversionOptionsSetMaxOperations(options: QraceControlConversionOptions | null, maxOperations: bigint): void;

/**
 * Says how long `1dt` is, in seconds. What is not above 0 is refused by what converts with the
 * options.
 */
export declare function conversionOptionsSetTimeStep(options: QraceControlConversionOptions | null, timeStep: number): void;

/**
 * Converts an OpenQASM 3 program to a schedule of gates that is run once, which
 * `qrace_control_compile_to_device` takes.
 *
 * `options` is null, or the values of the program's inputs and the files it includes. On success
 * `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
 */
export declare function convertToSchedule(qasm: string | null, options: QraceControlConversionOptions | null): Promise<QraceControlSchedule>;

/**
 * Reads a device configuration from JSON or YAML text, as `qrace_control_hardware_config_read` reads a
 * hardware configuration. Free it with `qrace_control_device_config_free`.
 */
export declare function deviceConfigRead(text: string | null, format: QraceControlFormat): QraceControlDeviceConfig;

/**
 * Writes a device configuration to `*json`. Free it with `qrace_control_free_string`.
 */
export declare function deviceConfigToJson(config: QraceControlDeviceConfig | null): string | null;

/**
 * Writes the version of the library that is loaded to `*version`, as `2027.1.4`. It may be
 * another than the one a program was compiled with. Free it with `qrace_control_free_string`.
 */
export declare function getVersion(): string | null;

/**
 * Reads a hardware configuration from JSON or YAML text.
 *
 * On success `*config` is a handle to free with `qrace_control_hardware_config_free`; on failure it is
 * null. A configuration with an attribute it should not have, one of the wrong type or one out of
 * its range is `QRACE_CONTROL_INVALID_INPUT`.
 */
export declare function hardwareConfigRead(text: string | null, format: QraceControlFormat): QraceControlHardwareConfig;

/**
 * Writes a hardware configuration to `*json`. Free it with `qrace_control_free_string`.
 */
export declare function hardwareConfigToJson(config: QraceControlHardwareConfig | null): string | null;

/**
 * Writes to `*values` the numbers, and to `*length` how many there are. The array is valid until
 * the numbers are freed, and null if there are none.
 */
export declare function numbersGet(numbers: QraceControlNumbers | null): bigint[];

/**
 * Makes an operation that does `body` only if the measurements with the `labels`, one at least,
 * came to 1 as `operator`, a `QraceControlTriggerOperator`, says: with one label, if its last
 * measurement came to 1. The body is copied.
 */
export declare function operationConditional(body: QraceControlOperation | null, labels: (string | null)[], operator: number): QraceControlOperation;

/**
 * Makes a measurement of a qubit that, if it is found in 1, turns it to 0 with an `X`.
 * `acq_label` and `average_segment_repetitions` are as for `qrace_control_operation_measure`.
 */
export declare function operationConditionalReset(qubit: string | null, acqLabel: string | null, averageSegmentRepetitions: boolean | null): QraceControlOperation;

/**
 * Makes a Gaussian with its derivative on the other quadrature. `sigma` is an eighth of the
 * duration if it is null. The clock is not optional.
 */
export declare function operationDragPulse(amplitude: number, beta: number, duration: number, port: string | null, clock: string | null, sigma: number | null, phase: number): QraceControlOperation;

/**
 * Makes a gate that is no more than its qubits: `qubits` are one for
 * a gate on one qubit, the control and the target for `QRACE_CONTROL_GATE_CZ` and `QRACE_CONTROL_GATE_CNOT`, and
 * one or more for `QRACE_CONTROL_GATE_H` and `QRACE_CONTROL_GATE_RESET`. `overrides` replace values of the device
 * configuration for this gate.
 *
 * On success `*operation` is a handle to free with `qrace_control_operation_free`; on failure it is null.
 * Each function that makes an operation does so, and fails with `QRACE_CONTROL_INVALID_INPUT` for a value
 * the operation cannot have.
 */
export declare function operationGate(gate: QraceControlGate, qubits: (string | null)[], overrides: QraceControlDeviceOverride[]): QraceControlOperation;

/**
 * Makes a Gaussian. `sigma` is an eighth of the duration if it is null.
 */
export declare function operationGaussPulse(amplitude: number, duration: number, port: string | null, clock: string | null, sigma: number | null, phase: number): QraceControlOperation;

/**
 * Makes nothing, for `duration` seconds.
 */
export declare function operationIdlePulse(duration: number): QraceControlOperation;

/**
 * Makes an integration of the input against weights: real ones for each path, spread evenly
 * over `duration`, or a square window if they are null. A null `duration` is a nanosecond per
 * weight. Its repetitions are averaged unless `average_segment_repetitions` points to false.
 */
export declare function operationIqIntegration(port: string | null, clock: string | null, duration: number | null, acqLabel: string | null, weightsA: number[], weightsB: number[], averageSegmentRepetitions: boolean | null): QraceControlOperation;

/**
 * Makes an operation that does `body` `repetitions` times, one after the other, as `strategy`,
 * a `QraceControlLoopStrategy`, says. The body is copied.
 */
export declare function operationLoop(body: QraceControlOperation | null, repetitions: number, strategy: number): QraceControlOperation;

/**
 * Makes a digital output high for a while.
 */
export declare function operationMarkerPulse(duration: number, port: string | null, clock: string | null, fineStartDelay: number, fineEndDelay: number): QraceControlOperation;

/**
 * Makes a measurement of qubits. The result is returned under `acq_label`, the device's if it is
 * null, by the protocol `acq_protocol`, such as `ThresholdedAcquisition`, `SSBIntegrationComplex`
 * if it is null. Its repetitions are averaged unless `average_segment_repetitions` points to
 * false. `feedback_trigger_label` is the name its result is sent under to a conditional
 * operation, or null.
 */
export declare function operationMeasure(qubits: (string | null)[], acqLabel: string | null, acqProtocol: string | null, averageSegmentRepetitions: boolean | null, feedbackTriggerLabel: string | null, overrides: QraceControlDeviceOverride[]): QraceControlOperation;

/**
 * Makes a pulse of `count` samples, each at its time in `t_samples` from the start of the
 * pulse, interpolated onto the instrument's time grid as `interpolation`, a
 * `QraceControlInterpolation`, says. `amplitude` scales them; null is 1.
 */
export declare function operationNumericalPulse(samples: QraceControlComplex[], tSamples: number[], port: string | null, clock: string | null, amplitude: QraceControlComplex | null, interpolation: number, phase: number): QraceControlOperation;

/**
 * Makes a line from zero to the amplitude.
 */
export declare function operationRampPulse(amplitude: number, duration: number, port: string | null, clock: string | null, phase: number): QraceControlOperation;

/**
 * Makes a reading of the phase a clock has by then, under a name.
 */
export declare function operationReadClockPhase(clock: string | null, reading: string | null): QraceControlOperation;

/**
 * Makes a reset of the phase of a clock to 0.
 */
export declare function operationResetClockPhase(clock: string | null): QraceControlOperation;

/**
 * Makes a rotation by `theta` about the axis in the equator at the angle `phi` from x.
 */
export declare function operationRxy(theta: number, phi: number, qubit: string | null, overrides: QraceControlDeviceOverride[]): QraceControlOperation;

/**
 * Makes a rotation by `theta` about z.
 */
export declare function operationRz(theta: number, qubit: string | null, overrides: QraceControlDeviceOverride[]): QraceControlOperation;

/**
 * Makes a schedule an operation of another, done as one. It is copied.
 */
export declare function operationSchedule(schedule: QraceControlSchedule | null): QraceControlOperation;

/**
 * Makes a setting of the frequency of a clock; a null `frequency` returns it to its own.
 */
export declare function operationSetClockFrequency(clock: string | null, frequency: number | null): QraceControlOperation;

/**
 * Makes a setting of the phase of a clock, whatever it was shifted by before.
 */
export declare function operationSetClockPhase(phase: number, clock: string | null): QraceControlOperation;

/**
 * Makes a setting of the phase of a clock to `phase` degrees and each of the `count`
 * readings times its factor.
 */
export declare function operationSetClockPhaseByReadings(phase: number, clock: string | null, names: (string | null)[], factors: number[]): QraceControlOperation;

/**
 * Makes a shift of the phase of a clock.
 */
export declare function operationShiftClockPhase(phaseShift: number, clock: string | null): QraceControlOperation;

/**
 * Makes a shift of the phase of a clock by `phase_shift` degrees and by each of the `count`
 * readings times its factor.
 */
export declare function operationShiftClockPhaseByReadings(phaseShift: number, clock: string | null, names: (string | null)[], factors: number[]): QraceControlOperation;

/**
 * Makes a square with Hann-shaped edges.
 */
export declare function operationSoftSquarePulse(amplitude: number, duration: number, port: string | null, clock: string | null, phase: number): QraceControlOperation;

/**
 * Makes a pulse of a constant amplitude. A null `clock` is `cl0.baseband`, as for each pulse
 * that has a default clock.
 */
export declare function operationSquarePulse(amplitude: QraceControlComplex, duration: number, port: string | null, clock: string | null, phase: number): QraceControlOperation;

/**
 * Makes a pulse of which a parameter steps each pass of the loop it is in: what `operation`
 * is given in the first pass, and `step` more in each pass after it. The parameter is the
 * amplitude of a pulse, the frequency of a `SetClockFrequency` in Hz, the shift of a
 * `ShiftClockPhase` in degrees, or the duration of an `IdlePulse` in seconds. `operation` is
 * copied.
 */
export declare function operationStepped(operation: QraceControlOperation | null, step: number): QraceControlOperation;

/**
 * Makes a wait of `duration` seconds and of each of the `count` stretches times its factor,
 * which compiling for a device solves.
 */
export declare function operationStretchDelay(duration: number, names: (string | null)[], factors: number[]): QraceControlOperation;

/**
 * Makes a point where lines meet, which the lines with a stretch end at.
 */
export declare function operationSynchronize(): QraceControlOperation;

/**
 * Makes an integration of the input whose result, rotated by `acq_rotation` degrees, is
 * compared with `acq_threshold`. `feedback_trigger_label` is the name the result is sent under
 * to a conditional operation, or null.
 */
export declare function operationThresholdedIqIntegration(port: string | null, clock: string | null, duration: number, acqLabel: string | null, acqRotation: number, acqThreshold: number, averageSegmentRepetitions: boolean | null, feedbackTriggerLabel: string | null): QraceControlOperation;

/**
 * Makes a count of the triggers on an input compared with `threshold`: 1 for the counts
 * `feedback_trigger_condition`, a `QraceControlTriggerCondition`, names.
 */
export declare function operationThresholdedTriggerCount(port: string | null, clock: string | null, duration: number, threshold: number, feedbackTriggerCondition: number, acqLabel: string | null, averageSegmentRepetitions: boolean | null, feedbackTriggerLabel: string | null): QraceControlOperation;

/**
 * Makes the mark of the instant that time tags with `QRACE_CONTROL_TIME_REF_TIMESTAMP` are counted from.
 */
export declare function operationTimestamp(port: string | null, clock: string | null): QraceControlOperation;

/**
 * Makes a record of the time of one trigger on an input: the one `time_source`, a
 * `QraceControlTimeSource`, names, counted from what `time_ref`, a `QraceControlTimeRef`, names. A null clock is
 * `digital`, as for each operation on a digital port. `time_ref_port` is the port whose first
 * trigger the time is counted from with `QRACE_CONTROL_TIME_REF_PORT`, and null otherwise.
 */
export declare function operationTimetag(duration: number, port: string | null, clock: string | null, acqLabel: string | null, averageSegmentRepetitions: boolean | null, timeSource: number, timeRef: number, timeRefPort: string | null, fineStartDelay: number, fineEndDelay: number): QraceControlOperation;

/**
 * Makes a record of the times of all the triggers on an input, as `qrace_control_operation_timetag`
 * counts them.
 */
export declare function operationTimetagTrace(duration: number, port: string | null, clock: string | null, acqLabel: string | null, timeRef: number, timeRefPort: string | null, fineStartDelay: number, fineEndDelay: number): QraceControlOperation;

/**
 * Makes a recording of the raw input.
 */
export declare function operationTrace(duration: number, port: string | null, clock: string | null, acqLabel: string | null): QraceControlOperation;

/**
 * Makes a count of the triggers on an input. The window opens `fine_start_delay` seconds after
 * the operation starts and closes `fine_end_delay` seconds after it ends, finer than a
 * nanosecond.
 */
export declare function operationTriggerCount(port: string | null, clock: string | null, duration: number, acqLabel: string | null, averageSegmentRepetitions: boolean | null, fineStartDelay: number, fineEndDelay: number): QraceControlOperation;

/**
 * Makes a count of the triggers on an input that keeps how many repetitions had each count.
 */
export declare function operationTriggerCountDistribution(port: string | null, clock: string | null, duration: number, acqLabel: string | null, fineStartDelay: number, fineEndDelay: number): QraceControlOperation;

/**
 * Makes a constant output level, which holds until it is set again.
 */
export declare function operationVoltageOffset(offsetPathI: number, offsetPathQ: number, port: string | null, clock: string | null): QraceControlOperation;

/**
 * Writes to `*output` the output at `index`, from 0; they are in the order of their names as
 * strings. Its pointers are valid until the outputs are freed.
 */
export declare function outputsGet(outputs: QraceControlOutputs | null, index: number): QraceControlOutput;

/**
 * Writes to `*count` how many outputs there are.
 */
export declare function outputsGetCount(outputs: QraceControlOutputs | null): number;

/**
 * Reads what a program, and the files it includes, declare, without converting it.
 *
 * `options` is null, or gives the files the program includes. `*json` becomes an object of
 * `qubit_registers` and `bit_registers` (each `name`, `size`, `is_global`),
 * `highest_hardware_qubit` (a number or null), `calibrations` (`name`, `qubits`,
 * `argument_count`, `has_result`), `externs` (`name`, `argument_count`) and `frames` (names).
 * Free it with
 * `qrace_control_free_string`.
 */
export declare function qasmInspect(qasm: string | null, options: QraceControlConversionOptions | null): Promise<string | null>;

/**
 * Parses an OpenQASM 3 program.
 *
 * `*json` becomes the syntax tree, in the shape of the Python package `openqasm3`: each node
 * an object with its type under `node`. Free it with `qrace_control_free_string`.
 */
export declare function qasmParse(qasm: string | null): Promise<string | null>;

/**
 * Arms the sequencers of prepared instructions, to be started by
 * `qrace_control_qblox_start_all_sequencers`. Anything still running on the cluster is stopped first,
 * and what the sequencers acquired before is cleared. Clusters joined by SYNQ play together
 * when each is armed before any is started.
 */
export declare function qbloxArm(cluster: QraceControlQbloxCluster | null, instructions: QraceControlClusterInstructions | null): Promise<void>;

/**
 * Readies a sequencer to start. What it acquired before is kept until `delete_acquisition_data`.
 */
export declare function qbloxArmSequencer(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number): Promise<void>;

/**
 * Empties the cluster's error queue. Fails with `QRACE_CONTROL_INSTRUMENT_ERROR` if it held anything.
 */
export declare function qbloxCheckErrorQueue(cluster: QraceControlQbloxCluster | null): Promise<void>;

/**
 * Compiles a timed schedule for the Qblox clusters of a hardware configuration.
 *
 * On success `*compiled` is a handle to free with `qrace_control_compiled_instructions_free`; on failure it
 * is null. `qrace_control_compiled_instructions_get_cluster` gives the instructions of each cluster.
 */
export declare function qbloxCompile(schedule: QraceControlTimedSchedule | null, hardware: QraceControlHardwareConfig | null): Promise<QraceControlCompiledInstructions>;

/**
 * Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to 5025).
 *
 * `timeout_ms` bounds the connection attempt and every later exchange with the cluster.
 * On success `*cluster` is a handle to close with `qrace_control_qblox_close`; on failure it is null.
 */
export declare function qbloxConnect(address: string | null, timeoutMs: number): Promise<QraceControlQbloxCluster>;

/**
 * Clears what a sequencer acquired, keeping its acquisitions.
 */
export declare function qbloxDeleteAcquisitionData(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number): Promise<void>;

/**
 * Writes to `*channels` the inputs a sequencer's acquisition paths are connected to, as
 * `qrace_control_qblox_get_channel_map` does for outputs. Readout modules only.
 */
export declare function qbloxGetAcquisitionChannelMap(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number): Promise<QraceControlChannels>;

/**
 * Writes to `*acquisitions` a handle of everything a sequencer acquired, by acquisition name,
 * which `qrace_control_acquisitions_get_count` and `qrace_control_acquisitions_get` read as arrays. Free it with
 * `qrace_control_acquisitions_free`; on failure it is null.
 */
export declare function qbloxGetAcquisitions(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number): Promise<QraceControlAcquisitions>;

/**
 * Writes to `*channels` a handle of the outputs a sequencer's paths are connected to, which
 * `qrace_control_channels_get` reads. Free it with `qrace_control_channels_free`; on failure it is null.
 */
export declare function qbloxGetChannelMap(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number): Promise<QraceControlChannels>;

/**
 * Writes to `*identity` what the cluster said it is when it was connected to. Its strings are
 * valid until the cluster is closed.
 */
export declare function qbloxGetIdentity(cluster: QraceControlQbloxCluster | null): Promise<QraceControlIdentity>;

/**
 * Writes to `*json` the configuration of a channel of a QTM. Free it with `qrace_control_free_string`.
 * Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that is not a QTM.
 */
export declare function qbloxGetIoChannelConfig(cluster: QraceControlQbloxCluster | null, slot: number, channel: number): Promise<string | null>;

/**
 * Writes to `*json` what the scope of a channel of a QTM recorded since it was last read: a
 * JSON list of its level each nanosecond, or of `[kind, time]` for each event, as the
 * channel's `scope_mode` says. Free it with `qrace_control_free_string`.
 */
export declare function qbloxGetIoChannelScopeData(cluster: QraceControlQbloxCluster | null, slot: number, channel: number): Promise<string | null>;

/**
 * Writes to `*module` the module at `index`, from 0, in the order of the slots. Its strings are
 * valid until the cluster is closed.
 */
export declare function qbloxGetModule(cluster: QraceControlQbloxCluster | null, index: number): Promise<QraceControlModule>;

/**
 * Writes to `*count` how many modules were in the cluster when it was connected to.
 */
export declare function qbloxGetModuleCount(cluster: QraceControlQbloxCluster | null): Promise<number>;

/**
 * Writes a setting of a module to `*value`. The parameters are those of
 * `qrace_control_qblox_set_module_parameter`.
 */
export declare function qbloxGetModuleParameter(cluster: QraceControlQbloxCluster | null, slot: number, parameter: QraceControlModuleParameter, index: number): Promise<number>;

/**
 * Writes to `*results` a handle of what a run of the instructions measured, by acquisition
 * label, which `qrace_control_results_get_count` and `qrace_control_results_get` read as arrays. Call it after
 * `qrace_control_qblox_wait_done`. Free it with `qrace_control_results_free`; on failure it is null.
 */
export declare function qbloxGetResults(cluster: QraceControlQbloxCluster | null, instructions: QraceControlClusterInstructions | null): Promise<QraceControlResults>;

/**
 * Writes to `*control` a handle to what stops the run of the cluster. Free it with
 * `qrace_control_run_control_free`; on failure it is null.
 *
 * Ask for it before the run is waited for: the cluster is used by one thread at a time. The
 * control is then used from another thread.
 */
export declare function qbloxGetRunControl(cluster: QraceControlQbloxCluster | null): Promise<QraceControlRunControl>;

/**
 * Writes to `*json` the configuration of a readout module's scope, which records raw input.
 * Free it with `qrace_control_free_string`. Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that does not
 * acquire.
 */
export declare function qbloxGetScopeConfig(cluster: QraceControlQbloxCluster | null, slot: number): Promise<string | null>;

/**
 * Writes the whole configuration of a sequencer to `*json`, as the cluster keeps it. Free it
 * with `qrace_control_free_string`.
 */
export declare function qbloxGetSequencerConfig(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number): Promise<string | null>;

/**
 * Writes to `*report` a handle of a sequencer's status, state and flags, which
 * `qrace_control_sequencer_report_get` reads. Free it with `qrace_control_sequencer_report_free`; on failure it is
 * null.
 */
export declare function qbloxGetSequencerStatus(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number): Promise<QraceControlSequencerReport>;

/**
 * Joins the bits of a register into one number for each repetition: bit `k` of the number is
 * what `register[k]` was measured as.
 *
 * `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
 * them; arrays a kind of values does not use may be null. `register` is the name of a register of
 * bits, or of one bit. On success `*numbers` is a handle, which `qrace_control_numbers_get` reads, to free
 * with `qrace_control_numbers_free`; on failure it is null. A result whose enums are none of theirs, whose
 * kind of values its protocol and bin mode do not have, or whose label is given twice is
 * `QRACE_CONTROL_INVALID_INPUT`, as is what is not a bit of the register.
 */
export declare function qbloxJoinBits(results: QraceControlAcquisitionResult[], register: string | null): Promise<QraceControlNumbers>;

/**
 * Sets the cluster up to run one cluster's instructions: its settings, and each sequencer's
 * program, waveforms, weights and acquisitions.
 */
export declare function qbloxPrepare(cluster: QraceControlQbloxCluster | null, instructions: QraceControlClusterInstructions | null): Promise<void>;

/**
 * Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
 */
export declare function qbloxSetAcquisitionChannelMap(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number, map: QraceControlChannelMap): Promise<void>;

/**
 * Connects a sequencer's paths to the module's outputs; a map of two empty lists disconnects it.
 */
export declare function qbloxSetChannelMap(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number, map: QraceControlChannelMap): Promise<void>;

/**
 * Sets a setting of a module that is one number. `index` says which output, input or oscillator
 * of the module.
 */
export declare function qbloxSetModuleParameter(cluster: QraceControlQbloxCluster | null, slot: number, parameter: QraceControlModuleParameter, index: number, value: number): Promise<void>;

/**
 * Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
 */
export declare function qbloxSetReferenceSource(cluster: QraceControlQbloxCluster | null, isInternal: boolean): Promise<void>;

/**
 * Starts the sequencers of prepared instructions together: `qrace_control_qblox_arm`, then
 * `qrace_control_qblox_start_all_sequencers`.
 */
export declare function qbloxStart(cluster: QraceControlQbloxCluster | null, instructions: QraceControlClusterInstructions | null): Promise<void>;

/**
 * Starts every armed sequencer of every module together.
 */
export declare function qbloxStartAllSequencers(cluster: QraceControlQbloxCluster | null): Promise<void>;

/**
 * Starts an armed sequencer.
 */
export declare function qbloxStartSequencer(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number): Promise<void>;

/**
 * Stops every sequencer of every module, armed ones included.
 */
export declare function qbloxStopAllSequencers(cluster: QraceControlQbloxCluster | null): Promise<void>;

/**
 * Stops a sequencer.
 */
export declare function qbloxStopSequencer(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number): Promise<void>;

/**
 * Moves the trace the module's scope recorded into the acquisition `name` of a sequencer, where
 * `qrace_control_qblox_get_acquisitions` finds it.
 */
export declare function qbloxStoreScopeAcquisition(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number, name: string | null): Promise<void>;

/**
 * Sets some values of the configuration of a channel of a QTM and leaves the rest as it is.
 * `changes_json` is a JSON object from the name of a value, such as `out_mode`, to what to
 * set it to. Fails with `QRACE_CONTROL_INVALID_INPUT` if the configuration has no such value.
 */
export declare function qbloxUpdateIoChannelConfig(cluster: QraceControlQbloxCluster | null, slot: number, channel: number, changesJson: string | null): Promise<void>;

/**
 * Sets some values of a scope's configuration, as `qrace_control_qblox_update_sequencer_config` does
 * for a sequencer.
 */
export declare function qbloxUpdateScopeConfig(cluster: QraceControlQbloxCluster | null, slot: number, changesJson: string | null): Promise<void>;

/**
 * Sets some values of a sequencer's configuration and leaves the rest as it is.
 *
 * `changes_json` is an object: each key is a JSON pointer into the configuration, such as
 * `/awg/0/nco/freq_hz`, and its value is what to put there. Fails with `QRACE_CONTROL_INVALID_INPUT` if
 * the configuration has no such value.
 */
export declare function qbloxUpdateSequencerConfig(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number, changesJson: string | null): Promise<void>;

/**
 * Replaces the sequence of a sequencer.
 */
export declare function qbloxUploadSequence(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number, sequence: QraceControlSequence | null): Promise<void>;

/**
 * Waits until every sequencer of the instructions has stopped. Fails with `QRACE_CONTROL_TIMEOUT`
 * if one is still running after `timeout_ms`, with `QRACE_CONTROL_INSTRUMENT_ERROR` if one stopped on an
 * error, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
 */
export declare function qbloxWaitDone(cluster: QraceControlQbloxCluster | null, instructions: QraceControlClusterInstructions | null, timeoutMs: number): Promise<void>;

/**
 * Waits until a sequencer is no longer running, then writes its status to `*report` as
 * `qrace_control_qblox_get_sequencer_status` does. Fails with `QRACE_CONTROL_TIMEOUT` if it is still running after
 * `timeout_ms`, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
 */
export declare function qbloxWaitForSequencer(cluster: QraceControlQbloxCluster | null, slot: number, sequencer: number, timeoutMs: number): Promise<QraceControlSequencerReport>;

/**
 * Writes to `*is_ramping` whether a call that ramps is under way on the rack: a set of a DAC
 * that has a ramp, or `qrace_control_spi_rack_set_dacs_zero`.
 */
export declare function rampControlIsRamping(control: QraceControlRampControl | null): boolean;

/**
 * Stops the ramp that is under way on the rack, if one is: its DAC stays at the step it is
 * on, and the call that ramps returns `QRACE_CONTROL_STOPPED`. `qrace_control_spi_rack_set_dacs_zero` is stopped
 * as a whole. Does nothing if no ramp is under way.
 */
export declare function rampControlStop(control: QraceControlRampControl | null): void;

/**
 * Writes to `*result` what the acquisition label at `index`, from 0, measured; the labels are
 * in their order as strings. Its pointers are valid until the results are freed.
 */
export declare function resultsGet(results: QraceControlResults | null, index: number): QraceControlAcquisitionResult;

/**
 * Writes to `*count` how many acquisition labels the results hold.
 */
export declare function resultsGetCount(results: QraceControlResults | null): number;

/**
 * Stops the run that was armed last: the call that waits for it stops every sequencer of the
 * cluster and returns `QRACE_CONTROL_STOPPED`, and so does one that waits for it later. The next run is
 * not stopped.
 */
export declare function runControlStop(control: QraceControlRunControl | null): void;

/**
 * Adds an operation where `placement` says, or, if it is null, where the one before it ends.
 * `constraints` are more places it may go. The operation is copied. The placement is checked
 * here: a label another operation has is `QRACE_CONTROL_INVALID_INPUT`. That each label it is placed
 * against is one an operation has is checked when the schedule is built.
 */
export declare function scheduleBuilderAdd(builder: QraceControlScheduleBuilder | null, operation: QraceControlOperation | null, placement: QraceControlPlacement | null, constraints: QraceControlTimingConstraint[]): void;

/**
 * Writes to `*schedule` the schedule of the operations added so far, checked. The builder is
 * left as it is, to add to and build again.
 *
 * On success `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
 */
export declare function scheduleBuilderBuild(builder: QraceControlScheduleBuilder | null): QraceControlSchedule;

/**
 * Starts a schedule called `name`, which may be null for none, run `repetitions` times.
 *
 * On success `*builder` is a handle to free with `qrace_control_schedule_builder_free`; on failure it is
 * null.
 */
export declare function scheduleBuilderNew(name: string | null, repetitions: number): QraceControlScheduleBuilder;

/**
 * Gives a clock the frequency the schedule runs it at, in hertz, in place of the device
 * configuration's.
 */
export declare function scheduleBuilderSetClock(builder: QraceControlScheduleBuilder | null, clock: string | null, frequency: number): void;

/**
 * Gives the schedule a length, in seconds: its operations end within it, and what follows it
 * waits for all of it.
 */
export declare function scheduleBuilderSetDuration(builder: QraceControlScheduleBuilder | null, duration: number): void;

/**
 * Reads a schedule of gates and pulse-level operations from JSON: `name`, `repetitions`,
 * `clocks` and `operations`. Free it with `qrace_control_schedule_free`.
 */
export declare function scheduleRead(text: string | null, format: QraceControlFormat): QraceControlSchedule;

/**
 * Writes a schedule to `*json`. Free it with `qrace_control_free_string`.
 */
export declare function scheduleToJson(schedule: QraceControlSchedule | null): string | null;

/**
 * Makes a copy of a schedule that is run `repetitions` times, at least once. On success
 * `*repeated` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
 */
export declare function scheduleWithRepetitions(schedule: QraceControlSchedule | null, repetitions: number): QraceControlSchedule;

/**
 * Makes a sequence of a Q1ASM program, its waveforms, its weights and its acquisitions, which
 * `qrace_control_qblox_upload_sequence` takes. All of them are copied. An array with a count of 0 may be
 * null.
 *
 * On success `*sequence` is a handle to free with `qrace_control_sequence_free`; on failure it is null. A
 * program that is not ASCII or too long, a name a cluster cannot hold or that is given twice, and
 * a sample outside -1 to 1 are `QRACE_CONTROL_INVALID_INPUT`.
 */
export declare function sequenceNew(program: string | null, waveforms: QraceControlWaveform[], weights: QraceControlWaveform[], acquisitions: QraceControlAcquisitionSpec[]): QraceControlSequence;

/**
 * Reads what a sequencer runs from JSON, in the layout of qblox-instruments' sequence files:
 * `program`, and `waveforms`, `weights` and `acquisitions` by name, each of which may be left
 * out; one that is `null` counts as left out. It is checked as `qrace_control_sequence_new` checks it. An attribute a sequence lacks, a name that
 * is given twice and a list where an object belongs are refused. Free it with
 * `qrace_control_sequence_free`.
 */
export declare function sequenceRead(text: string | null, format: QraceControlFormat): QraceControlSequence;

/**
 * Writes to `*status` the status a report holds. Its pointers are valid until the report is
 * freed.
 */
export declare function sequencerReportGet(report: QraceControlSequencerReport | null): QraceControlSequencerStatus;

/**
 * Adds the couplers of an SPI configuration, to set the current of each by its name: the S4g that
 * each is on, unless it was added before, and the ramp of its DAC. Nothing that the rack outputs
 * changes. `spi_config` is the text of an `spi_config.toml`, which qrace-tuner reads too.
 */
export declare function spiRackAddCouplers(rack: QraceControlSpiRack | null, spiConfig: string | null): Promise<void>;

/**
 * Says that the module at `address`, 1 to 15, is of `module_type`, and reads its DACs.
 * Nothing they output changes. A module is added before its DACs are used.
 */
export declare function spiRackAddSpiModule(rack: QraceControlSpiRack | null, address: number, moduleType: QraceControlSpiModuleType): Promise<void>;

/**
 * Makes a DAC go to each new value at once, which is how a DAC starts.
 */
export declare function spiRackClearRamp(rack: QraceControlSpiRack | null, module: number, dac: number): Promise<void>;

/**
 * Opens the serial port of an SPI rack's controller, such as `/dev/ttyACM0` or `COM4`, and
 * unlocks the rack. A port that starts with `socket://`, as `socket://127.0.0.1:5026` does, is
 * the TCP socket of an emulated rack.
 *
 * `timeout_ms` is how long the rack has to answer anything asked of it. On success `*rack` is a
 * handle to close with `qrace_control_spi_rack_close`; on failure it is null.
 */
export declare function spiRackConnect(port: string | null, timeoutMs: number): Promise<QraceControlSpiRack>;

/**
 * Writes the positive and the negative battery voltage, in volts, to `*positive` and
 * `*negative`.
 */
export declare function spiRackGetBatteryVoltages(rack: QraceControlSpiRack | null): Promise<{ positive: number; negative: number }>;

/**
 * Writes the current, in amperes, that biases a coupler to `*current`.
 */
export declare function spiRackGetCouplerCurrent(rack: QraceControlSpiRack | null, coupler: string | null): Promise<number>;

/**
 * Writes the current, in amperes, that a DAC of an S4g outputs to `*current`.
 */
export declare function spiRackGetCurrent(rack: QraceControlSpiRack | null, module: number, dac: number): Promise<number>;

/**
 * Writes the firmware version of the controller to `*text`, as plain text. Free it with
 * `qrace_control_free_string`.
 */
export declare function spiRackGetFirmwareVersion(rack: QraceControlSpiRack | null): Promise<string | null>;

/**
 * Writes the modules that were added to `*modules`.
 */
export declare function spiRackGetModules(rack: QraceControlSpiRack | null): Promise<QraceControlSpiModules>;

/**
 * Writes the ramp of a DAC to `*rate` and `*max_step`; both are 0 for a DAC with no ramp.
 */
export declare function spiRackGetRamp(rack: QraceControlSpiRack | null, module: number, dac: number): Promise<{ rate: number; maxStep: number }>;

/**
 * Writes a handle to what stops the ramps of a rack to `*control`. Free it with
 * `qrace_control_ramp_control_free`; on failure it is null.
 *
 * Ask for it before a ramp starts: the rack is used by one thread at a time, and a ramp
 * holds it until it is done. The control is then used from another thread.
 */
export declare function spiRackGetRampControl(rack: QraceControlSpiRack | null): Promise<QraceControlRampControl>;

/**
 * Writes the span of a DAC to `*span`.
 */
export declare function spiRackGetSpan(rack: QraceControlSpiRack | null, module: number, dac: number): Promise<QraceControlSpan>;

/**
 * Writes the smallest change a DAC makes in its span, in amperes or volts, to `*stepsize`.
 */
export declare function spiRackGetStepsize(rack: QraceControlSpiRack | null, module: number, dac: number): Promise<number>;

/**
 * Writes the temperature of the controller, in degrees Celsius, to `*temperature`.
 */
export declare function spiRackGetTemperature(rack: QraceControlSpiRack | null): Promise<number>;

/**
 * Writes the voltage, in volts, that a DAC of a D5a outputs to `*voltage`.
 */
export declare function spiRackGetVoltage(rack: QraceControlSpiRack | null, module: number, dac: number): Promise<number>;

/**
 * Sets the current, in amperes, that biases a coupler. It must be within the coupler's
 * `max_current`, either way. This returns when the coupler's ramp is done.
 */
export declare function spiRackSetCouplerCurrent(rack: QraceControlSpiRack | null, coupler: string | null, current: number): Promise<void>;

/**
 * Sets the current, in amperes, that DAC `dac` of the S4g at address `module` outputs. It
 * must be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is
 * done.
 */
export declare function spiRackSetCurrent(rack: QraceControlSpiRack | null, module: number, dac: number, current: number): Promise<void>;

/**
 * Sets every DAC of every module that was added to 0, each by its ramp if it has one.
 */
export declare function spiRackSetDacsZero(rack: QraceControlSpiRack | null): Promise<void>;

/**
 * Makes a DAC go to each new value in steps of at most `max_step`, in amperes or volts, at
 * `rate`, in amperes or volts a second. Both are above 0. A rate that takes more than a day
 * to cross the widest span of the module is taken for a mistake, and refused.
 */
export declare function spiRackSetRamp(rack: QraceControlSpiRack | null, module: number, dac: number, rate: number, maxStep: number): Promise<void>;

/**
 * Changes the span of a DAC to `span`, keeping what it outputs. Fails if the span does not
 * hold that.
 */
export declare function spiRackSetSpan(rack: QraceControlSpiRack | null, module: number, dac: number, span: QraceControlSpan): Promise<void>;

/**
 * Sets the voltage, in volts, that DAC `dac` of the D5a at address `module` outputs. It must
 * be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is done.
 */
export declare function spiRackSetVoltage(rack: QraceControlSpiRack | null, module: number, dac: number, voltage: number): Promise<void>;

/**
 * Reads a timed schedule from JSON. Free it with `qrace_control_timed_schedule_free`.
 */
export declare function timedScheduleRead(text: string | null, format: QraceControlFormat): QraceControlTimedSchedule;

/**
 * Writes a timed schedule to `*json`. Free it with `qrace_control_free_string`.
 */
export declare function timedScheduleToJson(schedule: QraceControlTimedSchedule | null): string | null;
