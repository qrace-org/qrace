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

import 'dart:ffi';

import 'native.dart' as native;
import 'runtime.dart';

/// What a node measured: its axes and variables by name, and what it was run with.
final class Dataset extends NativeHandle {
  Dataset(int address) : super(address, _finalizer, native.datasetFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_tuner_dataset_free'));
}

/// tergite-tuner's `device_config.toml`, checked.
final class DeviceConfig extends NativeHandle {
  DeviceConfig(int address) : super(address, _finalizer, native.deviceConfigFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_tuner_device_config_free'));
}

/// The device state, as tergite-tuner's `results.json`: each element's values, and its status per node.
final class DeviceState extends NativeHandle {
  DeviceState(int address) : super(address, _finalizer, native.deviceStateFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_tuner_device_state_free'));
}

/// The values an analysis found of one element, by name.
final class Fits extends NativeHandle {
  Fits(int address) : super(address, _finalizer, native.fitsFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_tuner_fits_free'));
}

/// A qblox-scheduler hardware configuration, checked as qrace-control checks it.
final class HardwareConfig extends NativeHandle {
  HardwareConfig(int address) : super(address, _finalizer, native.hardwareConfigFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_tuner_hardware_config_free'));
}

/// How far a session may go, checked.
final class Limits extends NativeHandle {
  Limits(int address) : super(address, _finalizer, native.limitsFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_tuner_limits_free'));
}

/// tergite-tuner's `node_config.toml`, checked.
final class NodeConfig extends NativeHandle {
  NodeConfig(int address) : super(address, _finalizer, native.nodeConfigFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_tuner_node_config_free'));
}

/// What a node found of each element, and what it measured, from `qrace_tuner_run_node` or a tune.
final class Run extends NativeHandle {
  Run(int address) : super(address, _finalizer, native.runFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_tuner_run_free'));
}

/// A calibration session: the device state, and the clusters it opened.
final class Session extends NativeHandle {
  Session(int address) : super(address, _finalizer, native.close, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_tuner_close'));
}

/// What a session is opened with: the qubits, the configurations, and where the instruments are. It is set up
/// by one thread at a time.
final class SessionConfig extends NativeHandle {
  SessionConfig(int address) : super(address, _finalizer, native.sessionConfigFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_tuner_session_config_free'));
}

/// tergite-tuner's `spi_config.toml`, checked.
final class SpiConfig extends NativeHandle {
  SpiConfig(int address) : super(address, _finalizer, native.spiConfigFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_tuner_spi_config_free'));
}

/// A tune of a session, or nodes of it run in order, as it goes from event to event. It is used by one thread at a
/// time.
final class Tune extends NativeHandle {
  Tune(int address) : super(address, _finalizer, native.tuneFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_tuner_tune_free'));
}

