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

import 'dart:ffi';

import 'native.dart' as native;
import 'runtime.dart';

/// What a sequencer acquired, by name, from `qrace_control_qblox_get_acquisitions`.
final class Acquisitions extends NativeHandle {
  Acquisitions(int address) : super(address, _finalizer, native.acquisitionsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_acquisitions_free'));
}

/// A channel map a cluster answered with, from `qrace_control_qblox_get_channel_map`.
final class Channels extends NativeHandle {
  Channels(int address) : super(address, _finalizer, native.channelsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_channels_free'));
}

/// What one cluster runs.
final class ClusterInstructions extends NativeHandle {
  ClusterInstructions(int address) : super(address, _finalizer, native.clusterInstructionsFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_cluster_instructions_free'));
}

/// The instructions of each cluster, by name, and the settings of the instruments outside them.
final class CompiledInstructions extends NativeHandle {
  CompiledInstructions(int address) : super(address, _finalizer, native.compiledInstructionsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_compiled_instructions_free'));
}

/// What an OpenQASM 3 program is given when it is converted: the values of its inputs, the files
/// it includes, how long `1dt` is and the device whose gates are timed.
final class ConversionOptions extends NativeHandle {
  ConversionOptions(int address) : super(address, _finalizer, native.conversionOptionsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_conversion_options_free'));
}

/// A qblox-scheduler device configuration, checked.
final class DeviceConfig extends NativeHandle {
  DeviceConfig(int address) : super(address, _finalizer, native.deviceConfigFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_device_config_free'));
}

/// A qblox-scheduler hardware configuration, checked.
final class HardwareConfig extends NativeHandle {
  HardwareConfig(int address) : super(address, _finalizer, native.hardwareConfigFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_hardware_config_free'));
}

/// The numbers `qrace_control_qblox_join_bits` made.
final class Numbers extends NativeHandle {
  Numbers(int address) : super(address, _finalizer, native.numbersFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_numbers_free'));
}

/// An operation of a schedule, checked.
final class Operation extends NativeHandle {
  Operation(int address) : super(address, _finalizer, native.operationFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_operation_free'));
}

/// The outputs of a program, by name, from `qrace_control_compute_outputs`.
final class Outputs extends NativeHandle {
  Outputs(int address) : super(address, _finalizer, native.outputsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_outputs_free'));
}

/// An open connection to a Qblox cluster. Use it from one thread at a time.
final class QbloxCluster extends NativeHandle {
  QbloxCluster(int address) : super(address, _finalizer, native.qbloxClose, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_qblox_close'));
}

/// What stops the ramps of an SPI rack, and tells whether one is under way. It may be used
/// from any thread, also while another uses the rack, and after the rack is closed.
final class RampControl extends NativeHandle {
  RampControl(int address) : super(address, _finalizer, native.rampControlFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_ramp_control_free'));
}

/// What a run measured, by acquisition label, from `qrace_control_qblox_get_results`.
final class Results extends NativeHandle {
  Results(int address) : super(address, _finalizer, native.resultsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_results_free'));
}

/// What stops the run of a cluster. It may be used from any thread, also while another uses the
/// cluster, and after the cluster is closed.
final class RunControl extends NativeHandle {
  RunControl(int address) : super(address, _finalizer, native.runControlFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_run_control_free'));
}

/// A schedule of gates and pulse-level operations, checked.
final class Schedule extends NativeHandle {
  Schedule(int address) : super(address, _finalizer, native.scheduleFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_schedule_free'));
}

/// A schedule being built: operations are added to it one by one.
final class ScheduleBuilder extends NativeHandle {
  ScheduleBuilder(int address) : super(address, _finalizer, native.scheduleBuilderFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_schedule_builder_free'));
}

/// What one sequencer runs, checked.
final class Sequence extends NativeHandle {
  Sequence(int address) : super(address, _finalizer, native.sequenceFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_sequence_free'));
}

/// What a sequencer answered, from `qrace_control_qblox_get_sequencer_status`.
final class SequencerReport extends NativeHandle {
  SequencerReport(int address) : super(address, _finalizer, native.sequencerReportFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_sequencer_report_free'));
}

/// An open connection to an SPI rack. It is used by one thread at a time.
final class SpiRack extends NativeHandle {
  SpiRack(int address) : super(address, _finalizer, native.spiRackClose, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_spi_rack_close'));
}

/// A schedule whose operations each have a time, checked.
final class TimedSchedule extends NativeHandle {
  TimedSchedule(int address) : super(address, _finalizer, native.timedScheduleFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_control_timed_schedule_free'));
}

