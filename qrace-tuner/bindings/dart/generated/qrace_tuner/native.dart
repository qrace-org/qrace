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

/// What the library has, as C sees it.
library;

import 'dart:ffi';

import 'runtime.dart' show library;

final class Axis extends Struct {
  external Pointer<Char> name;
  external Pointer<Double> values;
  @Size()
  external int length;
  external Pointer<Char> attributes;
}

final class Event extends Struct {
  @Int32()
  external int kind;
  external Pointer<Char> node;
  external Pointer<Pointer<Char>> elements;
  @Size()
  external int elementCount;
}

final class Fit extends Struct {
  external Pointer<Char> name;
  @Double()
  external double value;
  @Double()
  external double error;
  @Bool()
  external bool hasError;
}

final class Outcome extends Struct {
  external Pointer<Char> element;
  @Int32()
  external int status;
  external Pointer<Char> message;
}

final class Variable extends Struct {
  external Pointer<Char> name;
  external Pointer<Pointer<Char>> axes;
  @Size()
  external int axisCount;
  external Pointer<Double> real;
  external Pointer<Double> imaginary;
  @Size()
  external int length;
  external Pointer<Char> attributes;
}

final analyse = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_tuner_analyse');

final close = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_close');

final datasetFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_dataset_free');

final datasetGetAttributes = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_tuner_dataset_get_attributes');

final datasetGetAxis = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Axis>),
  int Function(Pointer<Void>, int, Pointer<Axis>)
>('qrace_tuner_dataset_get_axis');

final datasetGetAxisCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_tuner_dataset_get_axis_count');

final datasetGetVariable = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Variable>),
  int Function(Pointer<Void>, int, Pointer<Variable>)
>('qrace_tuner_dataset_get_variable');

final datasetGetVariableCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_tuner_dataset_get_variable_count');

final datasetRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_tuner_dataset_read');

final deviceConfigFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_device_config_free');

final deviceConfigRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_tuner_device_config_read');

final deviceConfigToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_tuner_device_config_to_json');

final deviceStateFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_device_state_free');

final deviceStateRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_tuner_device_state_read');

final deviceStateToCalibrationSeed = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_tuner_device_state_to_calibration_seed');

final deviceStateToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_tuner_device_state_to_json');

final fitsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_fits_free');

final fitsGet = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Fit>),
  int Function(Pointer<Void>, int, Pointer<Fit>)
>('qrace_tuner_fits_get');

final fitsGetCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_tuner_fits_get_count');

final freeString = library.lookupFunction<
  Void Function(Pointer<Char>),
  void Function(Pointer<Char>)
>('qrace_tuner_free_string');

final getDeviceFile = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_tuner_get_device_file');

final getDeviceState = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_tuner_get_device_state');

final hardwareConfigFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_hardware_config_free');

final hardwareConfigRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_tuner_hardware_config_read');

final hardwareConfigToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_tuner_hardware_config_to_json');

final lastErrorMessage = library.lookupFunction<
  Pointer<Char> Function(),
  Pointer<Char> Function()
>('qrace_tuner_last_error_message');

final limitsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_limits_free');

final limitsRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_tuner_limits_read');

final limitsToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_tuner_limits_to_json');

final nodeConfigFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_node_config_free');

final nodeConfigRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_tuner_node_config_read');

final nodeConfigToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_tuner_node_config_to_json');

final open = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_tuner_open');

final runFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_run_free');

final runGet = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Outcome>),
  int Function(Pointer<Void>, int, Pointer<Outcome>)
>('qrace_tuner_run_get');

final runGetCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_tuner_run_get_count');

final runGetDataset = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_tuner_run_get_dataset');

final runGetFits = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Void>>)
>('qrace_tuner_run_get_fits');

final runGetNode = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_tuner_run_get_node');

final runNode = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_tuner_run_node');

final sessionConfigAddCluster = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Char>),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Char>)
>('qrace_tuner_session_config_add_cluster');

final sessionConfigAddDependency = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Char>>, Size),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Char>>, int)
>('qrace_tuner_session_config_add_dependency');

final sessionConfigFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_session_config_free');

final sessionConfigNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Char>>, Size, Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Char>>, int, Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_tuner_session_config_new');

final sessionConfigSetCouplers = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>, Size),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>, int)
>('qrace_tuner_session_config_set_couplers');

final sessionConfigSetLimits = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>),
  int Function(Pointer<Void>, Pointer<Void>)
>('qrace_tuner_session_config_set_limits');

final sessionConfigSetNodeConfig = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>),
  int Function(Pointer<Void>, Pointer<Void>)
>('qrace_tuner_session_config_set_node_config');

final sessionConfigSetOutput = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>),
  int Function(Pointer<Void>, Pointer<Char>)
>('qrace_tuner_session_config_set_output');

final sessionConfigSetSpi = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Char>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Char>)
>('qrace_tuner_session_config_set_spi');

final sessionConfigSetStart = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>),
  int Function(Pointer<Void>, Pointer<Void>)
>('qrace_tuner_session_config_set_start');

final sessionConfigSetTimeout = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint64),
  int Function(Pointer<Void>, int)
>('qrace_tuner_session_config_set_timeout');

final spiConfigFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_spi_config_free');

final spiConfigRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_tuner_spi_config_read');

final spiConfigToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_tuner_spi_config_to_json');

final startNodes = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>, int, Pointer<Pointer<Void>>)
>('qrace_tuner_start_nodes');

final startTune = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_tuner_start_tune');

final stop = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_stop');

final tuneAdvance = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Bool>),
  int Function(Pointer<Void>, Pointer<Bool>)
>('qrace_tuner_tune_advance');

final tuneEnd = library.lookupFunction<
  Int32 Function(Pointer<Void>),
  int Function(Pointer<Void>)
>('qrace_tuner_tune_end');

final tuneFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_tuner_tune_free');

final tuneGetEvent = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Event>),
  int Function(Pointer<Void>, Pointer<Event>)
>('qrace_tuner_tune_get_event');

final tuneGetRun = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_tuner_tune_get_run');

