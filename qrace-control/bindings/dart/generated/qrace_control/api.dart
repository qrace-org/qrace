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

import '../../errors.dart' show makeLibraryError;
import 'enums.dart';
import 'handles.dart';
import 'structs.dart';
import 'native.dart' as native;
import 'runtime.dart';

export 'enums.dart';
export 'handles.dart';
export 'structs.dart';

/// The version of the library this was generated from.
const version = '2027.1.8';

/// The most modules an SPI rack holds: they are at the addresses 1 to 15.
const spiMaxModules = 15;

void check(int status) {
  if (status == 0) {
    return;
  }
  throw makeLibraryError(
    Status.read(status),
    readText(native.lastErrorMessage()) ?? '',
    native.lastErrorLine(),
    native.lastErrorColumn(),
    readText(native.lastErrorDetail()),
  );
}

String? takeText(Pointer<Char> text) {
  try {
    return readText(text);
  } finally {
    native.freeString(text);
  }
}

/// Writes to `*acquisition` the acquisition at `index`, from 0, in the order of the names as
/// strings. Its pointers are valid until the acquisitions are freed.
Acquisition acquisitionsGet(Acquisitions? acquisitions, int index_) {
  final acquisitionsAddress = getAddress(acquisitions);
  return runNow([acquisitions], () => _acquisitionsGet(acquisitionsAddress, index_));
}

Acquisition _acquisitionsGet(int acquisitionsAddress, int index_) {
  final arena = Arena();
  try {
    final acquisitionsNative = Pointer<Void>.fromAddress(acquisitionsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final acquisitionNative = arena<native.Acquisition>();
    check(native.acquisitionsGet(acquisitionsNative, indexNative, acquisitionNative));
    return Acquisition.read(acquisitionNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many acquisitions there are.
int acquisitionsGetCount(Acquisitions? acquisitions) {
  final acquisitionsAddress = getAddress(acquisitions);
  return runNow([acquisitions], () => _acquisitionsGetCount(acquisitionsAddress));
}

int _acquisitionsGetCount(int acquisitionsAddress) {
  final arena = Arena();
  try {
    final acquisitionsNative = Pointer<Void>.fromAddress(acquisitionsAddress);
    final countNative = arena<Size>();
    check(native.acquisitionsGetCount(acquisitionsNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*map` the channel map a handle holds. Its pointers are valid until the handle is
/// freed.
ChannelMap channelsGet(Channels? channels) {
  final channelsAddress = getAddress(channels);
  return runNow([channels], () => _channelsGet(channelsAddress));
}

ChannelMap _channelsGet(int channelsAddress) {
  final arena = Arena();
  try {
    final channelsNative = Pointer<Void>.fromAddress(channelsAddress);
    final mapNative = arena<native.ChannelMap>();
    check(native.channelsGet(channelsNative, mapNative));
    return ChannelMap.read(mapNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Reads one cluster's instructions from JSON, as `qrace_control_cluster_instructions_to_json` writes them.
/// An attribute they do not have, or one of the wrong type, is `QRACE_CONTROL_INVALID_INPUT`. Free them with
/// `qrace_control_cluster_instructions_free`.
ClusterInstructions clusterInstructionsRead(String? text, Format format) {
  return ClusterInstructions(runNow([], () => _clusterInstructionsRead(text, format)));
}

int _clusterInstructionsRead(String? text, Format format) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final formatNative = format.value;
    final instructionsNative = arena<Pointer<Void>>();
    check(native.clusterInstructionsRead(textNative, formatNative, instructionsNative));
    return instructionsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes one cluster's instructions to `*json`. Free it with `qrace_control_free_string`.
String? clusterInstructionsToJson(ClusterInstructions? instructions) {
  final instructionsAddress = getAddress(instructions);
  return runNow([instructions], () => _clusterInstructionsToJson(instructionsAddress));
}

String? _clusterInstructionsToJson(int instructionsAddress) {
  final arena = Arena();
  try {
    final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.clusterInstructionsToJson(instructionsNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.
///
/// `options` is null, or as for `qrace_control_convert_to_schedule`. On success `*compiled` is a handle to
/// free with `qrace_control_compiled_instructions_free`; on failure it is null.
Future<CompiledInstructions> compile(
  String? qasm,
  DeviceConfig? device,
  HardwareConfig? hardware,
  int repetitions,
  ConversionOptions? options,
) async {
  final deviceAddress = getAddress(device);
  final hardwareAddress = getAddress(hardware);
  final optionsAddress = getAddress(options);
  return CompiledInstructions(await runApart([device, hardware, options], () => _compile(qasm, deviceAddress, hardwareAddress, repetitions, optionsAddress)));
}

int _compile(String? qasm, int deviceAddress, int hardwareAddress, int repetitions, int optionsAddress) {
  final arena = Arena();
  try {
    final qasmNative = arena.copyText(qasm);
    final deviceNative = Pointer<Void>.fromAddress(deviceAddress);
    final hardwareNative = Pointer<Void>.fromAddress(hardwareAddress);
    final repetitionsNative = checkRange(repetitions, 0, 0xFFFFFFFF, 'repetitions');
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final compiledNative = arena<Pointer<Void>>();
    check(native.compile(qasmNative, deviceNative, hardwareNative, repetitionsNative, optionsNative, compiledNative));
    return compiledNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Compiles a schedule of gates and pulse-level operations to a timed schedule, which
/// `qrace_control_qblox_compile` takes.
///
/// On success `*timed` is a handle to free with `qrace_control_timed_schedule_free`; on failure it is null.
Future<TimedSchedule> compileToDevice(Schedule? schedule, DeviceConfig? device) async {
  final scheduleAddress = getAddress(schedule);
  final deviceAddress = getAddress(device);
  return TimedSchedule(await runApart([schedule, device], () => _compileToDevice(scheduleAddress, deviceAddress)));
}

int _compileToDevice(int scheduleAddress, int deviceAddress) {
  final arena = Arena();
  try {
    final scheduleNative = Pointer<Void>.fromAddress(scheduleAddress);
    final deviceNative = Pointer<Void>.fromAddress(deviceAddress);
    final timedNative = arena<Pointer<Void>>();
    check(native.compileToDevice(scheduleNative, deviceNative, timedNative));
    return timedNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*instructions` a handle of the instructions of the cluster `name`, which
/// `qrace_control_qblox_prepare` takes. Free it with `qrace_control_cluster_instructions_free`. Fails with
/// `QRACE_CONTROL_INVALID_INPUT`, and writes null, if no such cluster was compiled for.
ClusterInstructions compiledInstructionsGetCluster(CompiledInstructions? compiled, String? name) {
  final compiledAddress = getAddress(compiled);
  return ClusterInstructions(runNow([compiled], () => _compiledInstructionsGetCluster(compiledAddress, name)));
}

int _compiledInstructionsGetCluster(int compiledAddress, String? name) {
  final arena = Arena();
  try {
    final compiledNative = Pointer<Void>.fromAddress(compiledAddress);
    final nameNative = arena.copyText(name);
    final instructionsNative = arena<Pointer<Void>>();
    check(native.compiledInstructionsGetCluster(compiledNative, nameNative, instructionsNative));
    return instructionsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes the setting at `index`, from 0, of the local oscillators outside the clusters: to
/// `*name` what is set, `lo0.frequency`, in hertz, or `lo0.power`, and to `*value` what to set it
/// to. The string is valid until the instructions are freed.
({String? name, double value}) compiledInstructionsGetGeneric(CompiledInstructions? compiled, int index_) {
  final compiledAddress = getAddress(compiled);
  return runNow([compiled], () => _compiledInstructionsGetGeneric(compiledAddress, index_));
}

({String? name, double value}) _compiledInstructionsGetGeneric(int compiledAddress, int index_) {
  final arena = Arena();
  try {
    final compiledNative = Pointer<Void>.fromAddress(compiledAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final nameNative = arena<Pointer<Char>>();
    final valueNative = arena<Double>();
    check(native.compiledInstructionsGetGeneric(compiledNative, indexNative, nameNative, valueNative));
    return (name: readText(nameNative.value), value: valueNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many settings there are of the local oscillators outside the clusters.
int compiledInstructionsGetGenericCount(CompiledInstructions? compiled) {
  final compiledAddress = getAddress(compiled);
  return runNow([compiled], () => _compiledInstructionsGetGenericCount(compiledAddress));
}

int _compiledInstructionsGetGenericCount(int compiledAddress) {
  final arena = Arena();
  try {
    final compiledNative = Pointer<Void>.fromAddress(compiledAddress);
    final countNative = arena<Size>();
    check(native.compiledInstructionsGetGenericCount(compiledNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*name` the name of the cluster at `index`, from 0, which
/// `qrace_control_compiled_instructions_get_cluster` takes. The string is valid until the instructions are
/// freed.
String? compiledInstructionsGetName(CompiledInstructions? compiled, int index_) {
  final compiledAddress = getAddress(compiled);
  return runNow([compiled], () => _compiledInstructionsGetName(compiledAddress, index_));
}

String? _compiledInstructionsGetName(int compiledAddress, int index_) {
  final arena = Arena();
  try {
    final compiledNative = Pointer<Void>.fromAddress(compiledAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final nameNative = arena<Pointer<Char>>();
    check(native.compiledInstructionsGetName(compiledNative, indexNative, nameNative));
    return readText(nameNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many clusters were compiled for.
int compiledInstructionsGetNameCount(CompiledInstructions? compiled) {
  final compiledAddress = getAddress(compiled);
  return runNow([compiled], () => _compiledInstructionsGetNameCount(compiledAddress));
}

int _compiledInstructionsGetNameCount(int compiledAddress) {
  final arena = Arena();
  try {
    final compiledNative = Pointer<Void>.fromAddress(compiledAddress);
    final countNative = arena<Size>();
    check(native.compiledInstructionsGetNameCount(compiledNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes compiled instructions to `*json`: an object from cluster name to that cluster's
/// instructions, and beside them, under `generic`, what to set the local oscillators outside the
/// clusters to, if any. Free it with `qrace_control_free_string`.
String? compiledInstructionsToJson(CompiledInstructions? compiled) {
  final compiledAddress = getAddress(compiled);
  return runNow([compiled], () => _compiledInstructionsToJson(compiledAddress));
}

String? _compiledInstructionsToJson(int compiledAddress) {
  final arena = Arena();
  try {
    final compiledNative = Pointer<Void>.fromAddress(compiledAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.compiledInstructionsToJson(compiledNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Works out the `output` variables of an OpenQASM 3 program from what a run of it measured.
///
/// `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
/// them, of all the clusters that ran the program; `repetitions` is what it was compiled for,
/// and `options` is null or those it was compiled with. On success `*outputs` is a handle to
/// free with `qrace_control_outputs_free`; on failure it is null.
Future<Outputs> computeOutputs(
  String? qasm,
  ConversionOptions? options,
  List<AcquisitionResult> results,
  int repetitions,
) async {
  final optionsAddress = getAddress(options);
  return Outputs(await runApart([options], () => _computeOutputs(qasm, optionsAddress, results, repetitions)));
}

int _computeOutputs(String? qasm, int optionsAddress, List<AcquisitionResult> results, int repetitions) {
  final arena = Arena();
  try {
    final qasmNative = arena.copyText(qasm);
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final resultsNative = AcquisitionResult.copyAll(results, arena);
    final countNative = getLength('count', [results.length]);
    final repetitionsNative = checkRange(repetitions, 0, 0xFFFFFFFF, 'repetitions');
    final outputsNative = arena<Pointer<Void>>();
    check(native.computeOutputs(qasmNative, optionsNative, resultsNative, countNative, repetitionsNative, outputsNative));
    return outputsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Gives an `input` of the program that is a `bool`, or an array of them.
///
/// With no dimensions, `dimension_count` 0, the input is the one value of `values`. Else it is an
/// array of those dimensions, each at least 1, whose values are given one after the other, the
/// last dimension varying fastest, and `count` of them is the product of the dimensions. A name
/// that was given before is `QRACE_CONTROL_INVALID_INPUT`.
void conversionOptionsAddBools(
  ConversionOptions? options,
  String? name,
  List<bool> values,
  List<int> dimensions,
) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _conversionOptionsAddBools(optionsAddress, name, values, dimensions));
}

void _conversionOptionsAddBools(int optionsAddress, String? name, List<bool> values, List<int> dimensions) {
  final arena = Arena();
  try {
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final nameNative = arena.copyText(name);
    final valuesNative = arena.copyBools(values);
    final countNative = getLength('count', [values.length]);
    final dimensionsNative = arena.copySizes(dimensions, 'dimensions');
    final dimensionCountNative = getLength('dimension_count', [dimensions.length]);
    check(native.conversionOptionsAddBools(optionsNative, nameNative, valuesNative, countNative, dimensionsNative, dimensionCountNative));
  } finally {
    arena.freeAll();
  }
}

/// Gives an `input` of the program that is a number, a duration in seconds among them, or an
/// array of them, as `qrace_control_conversion_options_add_bools` does a `bool`. A value that is not finite
/// is `QRACE_CONTROL_INVALID_INPUT`.
void conversionOptionsAddFloats(
  ConversionOptions? options,
  String? name,
  List<double> values,
  List<int> dimensions,
) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _conversionOptionsAddFloats(optionsAddress, name, values, dimensions));
}

void _conversionOptionsAddFloats(
  int optionsAddress,
  String? name,
  List<double> values,
  List<int> dimensions,
) {
  final arena = Arena();
  try {
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final nameNative = arena.copyText(name);
    final valuesNative = arena.copyDoubles(values);
    final countNative = getLength('count', [values.length]);
    final dimensionsNative = arena.copySizes(dimensions, 'dimensions');
    final dimensionCountNative = getLength('dimension_count', [dimensions.length]);
    check(native.conversionOptionsAddFloats(optionsNative, nameNative, valuesNative, countNative, dimensionsNative, dimensionCountNative));
  } finally {
    arena.freeAll();
  }
}

/// Gives the text of a file the program includes, by the name it is included as. A name that was
/// given before is `QRACE_CONTROL_INVALID_INPUT`.
void conversionOptionsAddInclude(ConversionOptions? options, String? name, String? text) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _conversionOptionsAddInclude(optionsAddress, name, text));
}

void _conversionOptionsAddInclude(int optionsAddress, String? name, String? text) {
  final arena = Arena();
  try {
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final nameNative = arena.copyText(name);
    final textNative = arena.copyText(text);
    check(native.conversionOptionsAddInclude(optionsNative, nameNative, textNative));
  } finally {
    arena.freeAll();
  }
}

/// Gives an `input` of the program that is a whole number, or an array of them, as
/// `qrace_control_conversion_options_add_bools` does a `bool`.
void conversionOptionsAddIntegers(
  ConversionOptions? options,
  String? name,
  List<int> values,
  List<int> dimensions,
) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _conversionOptionsAddIntegers(optionsAddress, name, values, dimensions));
}

void _conversionOptionsAddIntegers(int optionsAddress, String? name, List<int> values, List<int> dimensions) {
  final arena = Arena();
  try {
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final nameNative = arena.copyText(name);
    final valuesNative = arena.copyInt64s(values);
    final countNative = getLength('count', [values.length]);
    final dimensionsNative = arena.copySizes(dimensions, 'dimensions');
    final dimensionCountNative = getLength('dimension_count', [dimensions.length]);
    check(native.conversionOptionsAddIntegers(optionsNative, nameNative, valuesNative, countNative, dimensionsNative, dimensionCountNative));
  } finally {
    arena.freeAll();
  }
}

/// Makes conversion options with nothing in them, to be given what a program takes with the
/// functions below. On success `*options` is a handle to free with `qrace_control_conversion_options_free`;
/// on failure it is null.
ConversionOptions conversionOptionsNew() {
  return ConversionOptions(runNow([], () => _conversionOptionsNew()));
}

int _conversionOptionsNew() {
  final arena = Arena();
  try {
    final optionsNative = arena<Pointer<Void>>();
    check(native.conversionOptionsNew(optionsNative));
    return optionsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Gives the device the program is for, which says how long its gates take: a `durationof` or a
/// `stretch` of them needs it, to be converted or to have its outputs worked out. `qrace_control_compile`
/// uses the device it compiles for, whatever is given here. The options keep a copy.
void conversionOptionsSetDevice(ConversionOptions? options, DeviceConfig? device) {
  final optionsAddress = getAddress(options);
  final deviceAddress = getAddress(device);
  return runNow([options, device], () => _conversionOptionsSetDevice(optionsAddress, deviceAddress));
}

void _conversionOptionsSetDevice(int optionsAddress, int deviceAddress) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final deviceNative = Pointer<Void>.fromAddress(deviceAddress);
  check(native.conversionOptionsSetDevice(optionsNative, deviceNative));
}

/// Says how a `for` over a range is converted whose passes differ only in what a loop of the
/// instrument can step: `strategy` is a `QraceControlLoopStrategy`. It is such a loop unless the
/// strategy is `QRACE_CONTROL_LOOP_STRATEGY_UNROLLED`, which writes every loop out, pass after pass.
void conversionOptionsSetLoopStrategy(ConversionOptions? options, int strategy) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _conversionOptionsSetLoopStrategy(optionsAddress, strategy));
}

void _conversionOptionsSetLoopStrategy(int optionsAddress, int strategy) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final strategyNative = checkRange(strategy, 0, 0xFFFFFFFF, 'strategy');
  check(native.conversionOptionsSetLoopStrategy(optionsNative, strategyNative));
}

/// Sets the most operations the schedule may have; a program that needs more is
/// `QRACE_CONTROL_STATUS_UNSUPPORTED`.
void conversionOptionsSetMaxOperations(ConversionOptions? options, int maxOperations) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _conversionOptionsSetMaxOperations(optionsAddress, maxOperations));
}

void _conversionOptionsSetMaxOperations(int optionsAddress, int maxOperations) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final maxOperationsNative = maxOperations;
  check(native.conversionOptionsSetMaxOperations(optionsNative, maxOperationsNative));
}

/// Says how long `1dt` is, in seconds. What is not above 0 is refused by what converts with the
/// options.
void conversionOptionsSetTimeStep(ConversionOptions? options, double timeStep) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _conversionOptionsSetTimeStep(optionsAddress, timeStep));
}

void _conversionOptionsSetTimeStep(int optionsAddress, double timeStep) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final timeStepNative = timeStep;
  check(native.conversionOptionsSetTimeStep(optionsNative, timeStepNative));
}

/// Converts an OpenQASM 3 program to a schedule of gates that is run once, which
/// `qrace_control_compile_to_device` takes.
///
/// `options` is null, or the values of the program's inputs and the files it includes. On success
/// `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
Future<Schedule> convertToSchedule(String? qasm, ConversionOptions? options) async {
  final optionsAddress = getAddress(options);
  return Schedule(await runApart([options], () => _convertToSchedule(qasm, optionsAddress)));
}

int _convertToSchedule(String? qasm, int optionsAddress) {
  final arena = Arena();
  try {
    final qasmNative = arena.copyText(qasm);
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final scheduleNative = arena<Pointer<Void>>();
    check(native.convertToSchedule(qasmNative, optionsNative, scheduleNative));
    return scheduleNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Reads a device configuration from JSON or YAML text, as `qrace_control_hardware_config_read` reads a
/// hardware configuration. Free it with `qrace_control_device_config_free`.
DeviceConfig deviceConfigRead(String? text, Format format) {
  return DeviceConfig(runNow([], () => _deviceConfigRead(text, format)));
}

int _deviceConfigRead(String? text, Format format) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final formatNative = format.value;
    final configNative = arena<Pointer<Void>>();
    check(native.deviceConfigRead(textNative, formatNative, configNative));
    return configNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes a device configuration to `*json`. Free it with `qrace_control_free_string`.
String? deviceConfigToJson(DeviceConfig? config) {
  final configAddress = getAddress(config);
  return runNow([config], () => _deviceConfigToJson(configAddress));
}

String? _deviceConfigToJson(int configAddress) {
  final arena = Arena();
  try {
    final configNative = Pointer<Void>.fromAddress(configAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.deviceConfigToJson(configNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes the version of the library that is loaded to `*version`, as `2027.1.8`. It may be
/// another than the one a program was compiled with. Free it with `qrace_control_free_string`.
String? getVersion() {
  return runNow([], () => _getVersion());
}

String? _getVersion() {
  final arena = Arena();
  try {
    final versionNative = arena<Pointer<Char>>();
    check(native.getVersion(versionNative));
    return takeText(versionNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Reads a hardware configuration from JSON or YAML text.
///
/// On success `*config` is a handle to free with `qrace_control_hardware_config_free`; on failure it is
/// null. A configuration with an attribute it should not have, one of the wrong type or one out of
/// its range is `QRACE_CONTROL_INVALID_INPUT`.
HardwareConfig hardwareConfigRead(String? text, Format format) {
  return HardwareConfig(runNow([], () => _hardwareConfigRead(text, format)));
}

int _hardwareConfigRead(String? text, Format format) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final formatNative = format.value;
    final configNative = arena<Pointer<Void>>();
    check(native.hardwareConfigRead(textNative, formatNative, configNative));
    return configNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes a hardware configuration to `*json`. Free it with `qrace_control_free_string`.
String? hardwareConfigToJson(HardwareConfig? config) {
  final configAddress = getAddress(config);
  return runNow([config], () => _hardwareConfigToJson(configAddress));
}

String? _hardwareConfigToJson(int configAddress) {
  final arena = Arena();
  try {
    final configNative = Pointer<Void>.fromAddress(configAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.hardwareConfigToJson(configNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*values` the numbers, and to `*length` how many there are. The array is valid until
/// the numbers are freed, and null if there are none.
List<int> numbersGet(Numbers? numbers) {
  final numbersAddress = getAddress(numbers);
  return runNow([numbers], () => _numbersGet(numbersAddress));
}

List<int> _numbersGet(int numbersAddress) {
  final arena = Arena();
  try {
    final numbersNative = Pointer<Void>.fromAddress(numbersAddress);
    final valuesNative = arena<Pointer<Uint64>>();
    final lengthNative = arena<Size>();
    check(native.numbersGet(numbersNative, valuesNative, lengthNative));
    return readArray(valuesNative.value, lengthNative.value, (index) => valuesNative.value[index]);
  } finally {
    arena.freeAll();
  }
}

/// Makes an operation that does `body` only if the measurements with the `labels`, one at least,
/// came to 1 as `operator`, a `QraceControlTriggerOperator`, says: with one label, if its last
/// measurement came to 1. The body is copied.
Operation operationConditional(Operation? body, List<String?> labels, int operator) {
  final bodyAddress = getAddress(body);
  return Operation(runNow([body], () => _operationConditional(bodyAddress, labels, operator)));
}

int _operationConditional(int bodyAddress, List<String?> labels, int operator) {
  final arena = Arena();
  try {
    final bodyNative = Pointer<Void>.fromAddress(bodyAddress);
    final labelsNative = arena.copyTexts(labels);
    final labelCountNative = getLength('label_count', [labels.length]);
    final operatorNative = checkRange(operator, 0, 0xFFFFFFFF, 'operator');
    final operationNative = arena<Pointer<Void>>();
    check(native.operationConditional(bodyNative, labelsNative, labelCountNative, operatorNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a measurement of a qubit that, if it is found in 1, turns it to 0 with an `X`.
/// `acq_label` and `average_segment_repetitions` are as for `qrace_control_operation_measure`.
Operation operationConditionalReset(String? qubit, String? acqLabel, bool? averageSegmentRepetitions) {
  return Operation(runNow([], () => _operationConditionalReset(qubit, acqLabel, averageSegmentRepetitions)));
}

int _operationConditionalReset(String? qubit, String? acqLabel, bool? averageSegmentRepetitions) {
  final arena = Arena();
  try {
    final qubitNative = arena.copyText(qubit);
    final acqLabelNative = arena.copyText(acqLabel);
    final averageSegmentRepetitionsNative = arena.copyBools([?averageSegmentRepetitions]);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationConditionalReset(qubitNative, acqLabelNative, averageSegmentRepetitionsNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a Gaussian with its derivative on the other quadrature. `sigma` is an eighth of the
/// duration if it is null. The clock is not optional.
Operation operationDragPulse(
  double amplitude,
  double beta,
  double duration,
  String? port,
  String? clock,
  double? sigma,
  double phase,
) {
  return Operation(runNow([], () => _operationDragPulse(amplitude, beta, duration, port, clock, sigma, phase)));
}

int _operationDragPulse(
  double amplitude,
  double beta,
  double duration,
  String? port,
  String? clock,
  double? sigma,
  double phase,
) {
  final arena = Arena();
  try {
    final amplitudeNative = amplitude;
    final betaNative = beta;
    final durationNative = duration;
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final sigmaNative = arena.copyDoubles([?sigma]);
    final phaseNative = phase;
    final operationNative = arena<Pointer<Void>>();
    check(native.operationDragPulse(amplitudeNative, betaNative, durationNative, portNative, clockNative, sigmaNative, phaseNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a gate that is no more than its qubits: `qubits` are one for
/// a gate on one qubit, the control and the target for `QRACE_CONTROL_GATE_CZ` and `QRACE_CONTROL_GATE_CNOT`, and
/// one or more for `QRACE_CONTROL_GATE_H` and `QRACE_CONTROL_GATE_RESET`. `overrides` replace values of the device
/// configuration for this gate.
///
/// On success `*operation` is a handle to free with `qrace_control_operation_free`; on failure it is null.
/// Each function that makes an operation does so, and fails with `QRACE_CONTROL_INVALID_INPUT` for a value
/// the operation cannot have.
Operation operationGate(Gate gate, List<String?> qubits, List<DeviceOverride> overrides) {
  return Operation(runNow([], () => _operationGate(gate, qubits, overrides)));
}

int _operationGate(Gate gate, List<String?> qubits, List<DeviceOverride> overrides) {
  final arena = Arena();
  try {
    final gateNative = gate.value;
    final qubitsNative = arena.copyTexts(qubits);
    final qubitCountNative = getLength('qubit_count', [qubits.length]);
    final overridesNative = DeviceOverride.copyAll(overrides, arena);
    final overrideCountNative = getLength('override_count', [overrides.length]);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationGate(gateNative, qubitsNative, qubitCountNative, overridesNative, overrideCountNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a Gaussian. `sigma` is an eighth of the duration if it is null.
Operation operationGaussPulse(
  double amplitude,
  double duration,
  String? port,
  String? clock,
  double? sigma,
  double phase,
) {
  return Operation(runNow([], () => _operationGaussPulse(amplitude, duration, port, clock, sigma, phase)));
}

int _operationGaussPulse(
  double amplitude,
  double duration,
  String? port,
  String? clock,
  double? sigma,
  double phase,
) {
  final arena = Arena();
  try {
    final amplitudeNative = amplitude;
    final durationNative = duration;
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final sigmaNative = arena.copyDoubles([?sigma]);
    final phaseNative = phase;
    final operationNative = arena<Pointer<Void>>();
    check(native.operationGaussPulse(amplitudeNative, durationNative, portNative, clockNative, sigmaNative, phaseNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes nothing, for `duration` seconds.
Operation operationIdlePulse(double duration) {
  return Operation(runNow([], () => _operationIdlePulse(duration)));
}

int _operationIdlePulse(double duration) {
  final arena = Arena();
  try {
    final durationNative = duration;
    final operationNative = arena<Pointer<Void>>();
    check(native.operationIdlePulse(durationNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes an integration of the input against weights: real ones for each path, spread evenly
/// over `duration`, or a square window if they are null. A null `duration` is a nanosecond per
/// weight. Its repetitions are averaged unless `average_segment_repetitions` points to false.
Operation operationIqIntegration(
  String? port,
  String? clock,
  double? duration,
  String? acqLabel,
  List<double> weightsA,
  List<double> weightsB,
  bool? averageSegmentRepetitions,
) {
  return Operation(runNow([], () => _operationIqIntegration(port, clock, duration, acqLabel, weightsA, weightsB, averageSegmentRepetitions)));
}

int _operationIqIntegration(
  String? port,
  String? clock,
  double? duration,
  String? acqLabel,
  List<double> weightsA,
  List<double> weightsB,
  bool? averageSegmentRepetitions,
) {
  final arena = Arena();
  try {
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final durationNative = arena.copyDoubles([?duration]);
    final acqLabelNative = arena.copyText(acqLabel);
    final weightsANative = arena.copyDoubles(weightsA);
    final weightsBNative = arena.copyDoubles(weightsB);
    final weightsCountNative = getLength('weights_count', [weightsA.length, weightsB.length]);
    final averageSegmentRepetitionsNative = arena.copyBools([?averageSegmentRepetitions]);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationIqIntegration(portNative, clockNative, durationNative, acqLabelNative, weightsANative, weightsBNative, weightsCountNative, averageSegmentRepetitionsNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes an operation that does `body` `repetitions` times, one after the other, as `strategy`,
/// a `QraceControlLoopStrategy`, says. The body is copied.
Operation operationLoop(Operation? body, int repetitions, int strategy) {
  final bodyAddress = getAddress(body);
  return Operation(runNow([body], () => _operationLoop(bodyAddress, repetitions, strategy)));
}

int _operationLoop(int bodyAddress, int repetitions, int strategy) {
  final arena = Arena();
  try {
    final bodyNative = Pointer<Void>.fromAddress(bodyAddress);
    final repetitionsNative = checkRange(repetitions, 0, 0xFFFFFFFF, 'repetitions');
    final strategyNative = checkRange(strategy, 0, 0xFFFFFFFF, 'strategy');
    final operationNative = arena<Pointer<Void>>();
    check(native.operationLoop(bodyNative, repetitionsNative, strategyNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a digital output high for a while.
Operation operationMarkerPulse(
  double duration,
  String? port,
  String? clock,
  double fineStartDelay,
  double fineEndDelay,
) {
  return Operation(runNow([], () => _operationMarkerPulse(duration, port, clock, fineStartDelay, fineEndDelay)));
}

int _operationMarkerPulse(
  double duration,
  String? port,
  String? clock,
  double fineStartDelay,
  double fineEndDelay,
) {
  final arena = Arena();
  try {
    final durationNative = duration;
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final fineStartDelayNative = fineStartDelay;
    final fineEndDelayNative = fineEndDelay;
    final operationNative = arena<Pointer<Void>>();
    check(native.operationMarkerPulse(durationNative, portNative, clockNative, fineStartDelayNative, fineEndDelayNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a measurement of qubits. The result is returned under `acq_label`, the device's if it is
/// null, by the protocol `acq_protocol`, such as `ThresholdedAcquisition`, `SSBIntegrationComplex`
/// if it is null. Its repetitions are averaged unless `average_segment_repetitions` points to
/// false. `feedback_trigger_label` is the name its result is sent under to a conditional
/// operation, or null.
Operation operationMeasure(
  List<String?> qubits,
  String? acqLabel,
  String? acqProtocol,
  bool? averageSegmentRepetitions,
  String? feedbackTriggerLabel,
  List<DeviceOverride> overrides,
) {
  return Operation(runNow([], () => _operationMeasure(qubits, acqLabel, acqProtocol, averageSegmentRepetitions, feedbackTriggerLabel, overrides)));
}

int _operationMeasure(
  List<String?> qubits,
  String? acqLabel,
  String? acqProtocol,
  bool? averageSegmentRepetitions,
  String? feedbackTriggerLabel,
  List<DeviceOverride> overrides,
) {
  final arena = Arena();
  try {
    final qubitsNative = arena.copyTexts(qubits);
    final qubitCountNative = getLength('qubit_count', [qubits.length]);
    final acqLabelNative = arena.copyText(acqLabel);
    final acqProtocolNative = arena.copyText(acqProtocol);
    final averageSegmentRepetitionsNative = arena.copyBools([?averageSegmentRepetitions]);
    final feedbackTriggerLabelNative = arena.copyText(feedbackTriggerLabel);
    final overridesNative = DeviceOverride.copyAll(overrides, arena);
    final overrideCountNative = getLength('override_count', [overrides.length]);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationMeasure(qubitsNative, qubitCountNative, acqLabelNative, acqProtocolNative, averageSegmentRepetitionsNative, feedbackTriggerLabelNative, overridesNative, overrideCountNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a pulse of `count` samples, each at its time in `t_samples` from the start of the
/// pulse, interpolated onto the instrument's time grid as `interpolation`, a
/// `QraceControlInterpolation`, says. `amplitude` scales them; null is 1.
Operation operationNumericalPulse(
  List<Complex> samples,
  List<double> tSamples,
  String? port,
  String? clock,
  Complex? amplitude,
  int interpolation,
  double phase,
) {
  return Operation(runNow([], () => _operationNumericalPulse(samples, tSamples, port, clock, amplitude, interpolation, phase)));
}

int _operationNumericalPulse(
  List<Complex> samples,
  List<double> tSamples,
  String? port,
  String? clock,
  Complex? amplitude,
  int interpolation,
  double phase,
) {
  final arena = Arena();
  try {
    final samplesNative = Complex.copyAll(samples, arena);
    final tSamplesNative = arena.copyDoubles(tSamples);
    final countNative = getLength('count', [samples.length, tSamples.length]);
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final amplitudeNative = Complex.copyAll([?amplitude], arena);
    final interpolationNative = checkRange(interpolation, 0, 0xFFFFFFFF, 'interpolation');
    final phaseNative = phase;
    final operationNative = arena<Pointer<Void>>();
    check(native.operationNumericalPulse(samplesNative, tSamplesNative, countNative, portNative, clockNative, amplitudeNative, interpolationNative, phaseNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a line from zero to the amplitude.
Operation operationRampPulse(double amplitude, double duration, String? port, String? clock, double phase) {
  return Operation(runNow([], () => _operationRampPulse(amplitude, duration, port, clock, phase)));
}

int _operationRampPulse(double amplitude, double duration, String? port, String? clock, double phase) {
  final arena = Arena();
  try {
    final amplitudeNative = amplitude;
    final durationNative = duration;
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final phaseNative = phase;
    final operationNative = arena<Pointer<Void>>();
    check(native.operationRampPulse(amplitudeNative, durationNative, portNative, clockNative, phaseNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a reading of the phase a clock has by then, under a name.
Operation operationReadClockPhase(String? clock, String? reading) {
  return Operation(runNow([], () => _operationReadClockPhase(clock, reading)));
}

int _operationReadClockPhase(String? clock, String? reading) {
  final arena = Arena();
  try {
    final clockNative = arena.copyText(clock);
    final readingNative = arena.copyText(reading);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationReadClockPhase(clockNative, readingNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a reset of the phase of a clock to 0.
Operation operationResetClockPhase(String? clock) {
  return Operation(runNow([], () => _operationResetClockPhase(clock)));
}

int _operationResetClockPhase(String? clock) {
  final arena = Arena();
  try {
    final clockNative = arena.copyText(clock);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationResetClockPhase(clockNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a rotation by `theta` about the axis in the equator at the angle `phi` from x.
Operation operationRxy(double theta, double phi, String? qubit, List<DeviceOverride> overrides) {
  return Operation(runNow([], () => _operationRxy(theta, phi, qubit, overrides)));
}

int _operationRxy(double theta, double phi, String? qubit, List<DeviceOverride> overrides) {
  final arena = Arena();
  try {
    final thetaNative = theta;
    final phiNative = phi;
    final qubitNative = arena.copyText(qubit);
    final overridesNative = DeviceOverride.copyAll(overrides, arena);
    final overrideCountNative = getLength('override_count', [overrides.length]);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationRxy(thetaNative, phiNative, qubitNative, overridesNative, overrideCountNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a rotation by `theta` about z.
Operation operationRz(double theta, String? qubit, List<DeviceOverride> overrides) {
  return Operation(runNow([], () => _operationRz(theta, qubit, overrides)));
}

int _operationRz(double theta, String? qubit, List<DeviceOverride> overrides) {
  final arena = Arena();
  try {
    final thetaNative = theta;
    final qubitNative = arena.copyText(qubit);
    final overridesNative = DeviceOverride.copyAll(overrides, arena);
    final overrideCountNative = getLength('override_count', [overrides.length]);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationRz(thetaNative, qubitNative, overridesNative, overrideCountNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a schedule an operation of another, done as one. It is copied.
Operation operationSchedule(Schedule? schedule) {
  final scheduleAddress = getAddress(schedule);
  return Operation(runNow([schedule], () => _operationSchedule(scheduleAddress)));
}

int _operationSchedule(int scheduleAddress) {
  final arena = Arena();
  try {
    final scheduleNative = Pointer<Void>.fromAddress(scheduleAddress);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationSchedule(scheduleNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a setting of the frequency of a clock; a null `frequency` returns it to its own.
Operation operationSetClockFrequency(String? clock, double? frequency) {
  return Operation(runNow([], () => _operationSetClockFrequency(clock, frequency)));
}

int _operationSetClockFrequency(String? clock, double? frequency) {
  final arena = Arena();
  try {
    final clockNative = arena.copyText(clock);
    final frequencyNative = arena.copyDoubles([?frequency]);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationSetClockFrequency(clockNative, frequencyNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a setting of the phase of a clock, whatever it was shifted by before.
Operation operationSetClockPhase(double phase, String? clock) {
  return Operation(runNow([], () => _operationSetClockPhase(phase, clock)));
}

int _operationSetClockPhase(double phase, String? clock) {
  final arena = Arena();
  try {
    final phaseNative = phase;
    final clockNative = arena.copyText(clock);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationSetClockPhase(phaseNative, clockNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a setting of the phase of a clock to `phase` degrees and each of the `count`
/// readings times its factor.
Operation operationSetClockPhaseByReadings(
  double phase,
  String? clock,
  List<String?> names,
  List<double> factors,
) {
  return Operation(runNow([], () => _operationSetClockPhaseByReadings(phase, clock, names, factors)));
}

int _operationSetClockPhaseByReadings(
  double phase,
  String? clock,
  List<String?> names,
  List<double> factors,
) {
  final arena = Arena();
  try {
    final phaseNative = phase;
    final clockNative = arena.copyText(clock);
    final namesNative = arena.copyTexts(names);
    final factorsNative = arena.copyDoubles(factors);
    final countNative = getLength('count', [names.length, factors.length]);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationSetClockPhaseByReadings(phaseNative, clockNative, namesNative, factorsNative, countNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a shift of the phase of a clock.
Operation operationShiftClockPhase(double phaseShift, String? clock) {
  return Operation(runNow([], () => _operationShiftClockPhase(phaseShift, clock)));
}

int _operationShiftClockPhase(double phaseShift, String? clock) {
  final arena = Arena();
  try {
    final phaseShiftNative = phaseShift;
    final clockNative = arena.copyText(clock);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationShiftClockPhase(phaseShiftNative, clockNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a shift of the phase of a clock by `phase_shift` degrees and by each of the `count`
/// readings times its factor.
Operation operationShiftClockPhaseByReadings(
  double phaseShift,
  String? clock,
  List<String?> names,
  List<double> factors,
) {
  return Operation(runNow([], () => _operationShiftClockPhaseByReadings(phaseShift, clock, names, factors)));
}

int _operationShiftClockPhaseByReadings(
  double phaseShift,
  String? clock,
  List<String?> names,
  List<double> factors,
) {
  final arena = Arena();
  try {
    final phaseShiftNative = phaseShift;
    final clockNative = arena.copyText(clock);
    final namesNative = arena.copyTexts(names);
    final factorsNative = arena.copyDoubles(factors);
    final countNative = getLength('count', [names.length, factors.length]);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationShiftClockPhaseByReadings(phaseShiftNative, clockNative, namesNative, factorsNative, countNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a square with Hann-shaped edges.
Operation operationSoftSquarePulse(
  double amplitude,
  double duration,
  String? port,
  String? clock,
  double phase,
) {
  return Operation(runNow([], () => _operationSoftSquarePulse(amplitude, duration, port, clock, phase)));
}

int _operationSoftSquarePulse(double amplitude, double duration, String? port, String? clock, double phase) {
  final arena = Arena();
  try {
    final amplitudeNative = amplitude;
    final durationNative = duration;
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final phaseNative = phase;
    final operationNative = arena<Pointer<Void>>();
    check(native.operationSoftSquarePulse(amplitudeNative, durationNative, portNative, clockNative, phaseNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a pulse of a constant amplitude. A null `clock` is `cl0.baseband`, as for each pulse
/// that has a default clock.
Operation operationSquarePulse(
  Complex amplitude,
  double duration,
  String? port,
  String? clock,
  double phase,
) {
  return Operation(runNow([], () => _operationSquarePulse(amplitude, duration, port, clock, phase)));
}

int _operationSquarePulse(Complex amplitude, double duration, String? port, String? clock, double phase) {
  final arena = Arena();
  try {
    final amplitudeNative = Complex.copyAll([amplitude], arena).ref;
    final durationNative = duration;
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final phaseNative = phase;
    final operationNative = arena<Pointer<Void>>();
    check(native.operationSquarePulse(amplitudeNative, durationNative, portNative, clockNative, phaseNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a pulse of which a parameter steps each pass of the loop it is in: what `operation`
/// is given in the first pass, and `step` more in each pass after it. The parameter is the
/// amplitude of a pulse, the frequency of a `SetClockFrequency` in Hz, the shift of a
/// `ShiftClockPhase` in degrees, or the duration of an `IdlePulse` in seconds. `operation` is
/// copied.
Operation operationStepped(Operation? operation, double step) {
  final operationAddress = getAddress(operation);
  return Operation(runNow([operation], () => _operationStepped(operationAddress, step)));
}

int _operationStepped(int operationAddress, double step) {
  final arena = Arena();
  try {
    final operationNative = Pointer<Void>.fromAddress(operationAddress);
    final stepNative = step;
    final steppedNative = arena<Pointer<Void>>();
    check(native.operationStepped(operationNative, stepNative, steppedNative));
    return steppedNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a wait of `duration` seconds and of each of the `count` stretches times its factor,
/// which compiling for a device solves.
Operation operationStretchDelay(double duration, List<String?> names, List<double> factors) {
  return Operation(runNow([], () => _operationStretchDelay(duration, names, factors)));
}

int _operationStretchDelay(double duration, List<String?> names, List<double> factors) {
  final arena = Arena();
  try {
    final durationNative = duration;
    final namesNative = arena.copyTexts(names);
    final factorsNative = arena.copyDoubles(factors);
    final countNative = getLength('count', [names.length, factors.length]);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationStretchDelay(durationNative, namesNative, factorsNative, countNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a point where lines meet, which the lines with a stretch end at.
Operation operationSynchronize() {
  return Operation(runNow([], () => _operationSynchronize()));
}

int _operationSynchronize() {
  final arena = Arena();
  try {
    final operationNative = arena<Pointer<Void>>();
    check(native.operationSynchronize(operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes an integration of the input whose result, rotated by `acq_rotation` degrees, is
/// compared with `acq_threshold`. `feedback_trigger_label` is the name the result is sent under
/// to a conditional operation, or null.
Operation operationThresholdedIqIntegration(
  String? port,
  String? clock,
  double duration,
  String? acqLabel,
  double acqRotation,
  double acqThreshold,
  bool? averageSegmentRepetitions,
  String? feedbackTriggerLabel,
) {
  return Operation(runNow([], () => _operationThresholdedIqIntegration(port, clock, duration, acqLabel, acqRotation, acqThreshold, averageSegmentRepetitions, feedbackTriggerLabel)));
}

int _operationThresholdedIqIntegration(
  String? port,
  String? clock,
  double duration,
  String? acqLabel,
  double acqRotation,
  double acqThreshold,
  bool? averageSegmentRepetitions,
  String? feedbackTriggerLabel,
) {
  final arena = Arena();
  try {
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final durationNative = duration;
    final acqLabelNative = arena.copyText(acqLabel);
    final acqRotationNative = acqRotation;
    final acqThresholdNative = acqThreshold;
    final averageSegmentRepetitionsNative = arena.copyBools([?averageSegmentRepetitions]);
    final feedbackTriggerLabelNative = arena.copyText(feedbackTriggerLabel);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationThresholdedIqIntegration(portNative, clockNative, durationNative, acqLabelNative, acqRotationNative, acqThresholdNative, averageSegmentRepetitionsNative, feedbackTriggerLabelNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a count of the triggers on an input compared with `threshold`: 1 for the counts
/// `feedback_trigger_condition`, a `QraceControlTriggerCondition`, names.
Operation operationThresholdedTriggerCount(
  String? port,
  String? clock,
  double duration,
  int threshold,
  int feedbackTriggerCondition,
  String? acqLabel,
  bool? averageSegmentRepetitions,
  String? feedbackTriggerLabel,
) {
  return Operation(runNow([], () => _operationThresholdedTriggerCount(port, clock, duration, threshold, feedbackTriggerCondition, acqLabel, averageSegmentRepetitions, feedbackTriggerLabel)));
}

int _operationThresholdedTriggerCount(
  String? port,
  String? clock,
  double duration,
  int threshold,
  int feedbackTriggerCondition,
  String? acqLabel,
  bool? averageSegmentRepetitions,
  String? feedbackTriggerLabel,
) {
  final arena = Arena();
  try {
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final durationNative = duration;
    final thresholdNative = checkRange(threshold, 0, 0xFFFFFFFF, 'threshold');
    final feedbackTriggerConditionNative = checkRange(feedbackTriggerCondition, 0, 0xFFFFFFFF, 'feedback_trigger_condition');
    final acqLabelNative = arena.copyText(acqLabel);
    final averageSegmentRepetitionsNative = arena.copyBools([?averageSegmentRepetitions]);
    final feedbackTriggerLabelNative = arena.copyText(feedbackTriggerLabel);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationThresholdedTriggerCount(portNative, clockNative, durationNative, thresholdNative, feedbackTriggerConditionNative, acqLabelNative, averageSegmentRepetitionsNative, feedbackTriggerLabelNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes the mark of the instant that time tags with `QRACE_CONTROL_TIME_REF_TIMESTAMP` are counted from.
Operation operationTimestamp(String? port, String? clock) {
  return Operation(runNow([], () => _operationTimestamp(port, clock)));
}

int _operationTimestamp(String? port, String? clock) {
  final arena = Arena();
  try {
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationTimestamp(portNative, clockNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a record of the time of one trigger on an input: the one `time_source`, a
/// `QraceControlTimeSource`, names, counted from what `time_ref`, a `QraceControlTimeRef`, names. A null clock is
/// `digital`, as for each operation on a digital port. `time_ref_port` is the port whose first
/// trigger the time is counted from with `QRACE_CONTROL_TIME_REF_PORT`, and null otherwise.
Operation operationTimetag(
  double duration,
  String? port,
  String? clock,
  String? acqLabel,
  bool? averageSegmentRepetitions,
  int timeSource,
  int timeRef,
  String? timeRefPort,
  double fineStartDelay,
  double fineEndDelay,
) {
  return Operation(runNow([], () => _operationTimetag(duration, port, clock, acqLabel, averageSegmentRepetitions, timeSource, timeRef, timeRefPort, fineStartDelay, fineEndDelay)));
}

int _operationTimetag(
  double duration,
  String? port,
  String? clock,
  String? acqLabel,
  bool? averageSegmentRepetitions,
  int timeSource,
  int timeRef,
  String? timeRefPort,
  double fineStartDelay,
  double fineEndDelay,
) {
  final arena = Arena();
  try {
    final durationNative = duration;
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final acqLabelNative = arena.copyText(acqLabel);
    final averageSegmentRepetitionsNative = arena.copyBools([?averageSegmentRepetitions]);
    final timeSourceNative = checkRange(timeSource, 0, 0xFFFFFFFF, 'time_source');
    final timeRefNative = checkRange(timeRef, 0, 0xFFFFFFFF, 'time_ref');
    final timeRefPortNative = arena.copyText(timeRefPort);
    final fineStartDelayNative = fineStartDelay;
    final fineEndDelayNative = fineEndDelay;
    final operationNative = arena<Pointer<Void>>();
    check(native.operationTimetag(durationNative, portNative, clockNative, acqLabelNative, averageSegmentRepetitionsNative, timeSourceNative, timeRefNative, timeRefPortNative, fineStartDelayNative, fineEndDelayNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a record of the times of all the triggers on an input, as `qrace_control_operation_timetag`
/// counts them.
Operation operationTimetagTrace(
  double duration,
  String? port,
  String? clock,
  String? acqLabel,
  int timeRef,
  String? timeRefPort,
  double fineStartDelay,
  double fineEndDelay,
) {
  return Operation(runNow([], () => _operationTimetagTrace(duration, port, clock, acqLabel, timeRef, timeRefPort, fineStartDelay, fineEndDelay)));
}

int _operationTimetagTrace(
  double duration,
  String? port,
  String? clock,
  String? acqLabel,
  int timeRef,
  String? timeRefPort,
  double fineStartDelay,
  double fineEndDelay,
) {
  final arena = Arena();
  try {
    final durationNative = duration;
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final acqLabelNative = arena.copyText(acqLabel);
    final timeRefNative = checkRange(timeRef, 0, 0xFFFFFFFF, 'time_ref');
    final timeRefPortNative = arena.copyText(timeRefPort);
    final fineStartDelayNative = fineStartDelay;
    final fineEndDelayNative = fineEndDelay;
    final operationNative = arena<Pointer<Void>>();
    check(native.operationTimetagTrace(durationNative, portNative, clockNative, acqLabelNative, timeRefNative, timeRefPortNative, fineStartDelayNative, fineEndDelayNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a recording of the raw input.
Operation operationTrace(double duration, String? port, String? clock, String? acqLabel) {
  return Operation(runNow([], () => _operationTrace(duration, port, clock, acqLabel)));
}

int _operationTrace(double duration, String? port, String? clock, String? acqLabel) {
  final arena = Arena();
  try {
    final durationNative = duration;
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final acqLabelNative = arena.copyText(acqLabel);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationTrace(durationNative, portNative, clockNative, acqLabelNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a count of the triggers on an input. The window opens `fine_start_delay` seconds after
/// the operation starts and closes `fine_end_delay` seconds after it ends, finer than a
/// nanosecond.
Operation operationTriggerCount(
  String? port,
  String? clock,
  double duration,
  String? acqLabel,
  bool? averageSegmentRepetitions,
  double fineStartDelay,
  double fineEndDelay,
) {
  return Operation(runNow([], () => _operationTriggerCount(port, clock, duration, acqLabel, averageSegmentRepetitions, fineStartDelay, fineEndDelay)));
}

int _operationTriggerCount(
  String? port,
  String? clock,
  double duration,
  String? acqLabel,
  bool? averageSegmentRepetitions,
  double fineStartDelay,
  double fineEndDelay,
) {
  final arena = Arena();
  try {
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final durationNative = duration;
    final acqLabelNative = arena.copyText(acqLabel);
    final averageSegmentRepetitionsNative = arena.copyBools([?averageSegmentRepetitions]);
    final fineStartDelayNative = fineStartDelay;
    final fineEndDelayNative = fineEndDelay;
    final operationNative = arena<Pointer<Void>>();
    check(native.operationTriggerCount(portNative, clockNative, durationNative, acqLabelNative, averageSegmentRepetitionsNative, fineStartDelayNative, fineEndDelayNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a count of the triggers on an input that keeps how many repetitions had each count.
Operation operationTriggerCountDistribution(
  String? port,
  String? clock,
  double duration,
  String? acqLabel,
  double fineStartDelay,
  double fineEndDelay,
) {
  return Operation(runNow([], () => _operationTriggerCountDistribution(port, clock, duration, acqLabel, fineStartDelay, fineEndDelay)));
}

int _operationTriggerCountDistribution(
  String? port,
  String? clock,
  double duration,
  String? acqLabel,
  double fineStartDelay,
  double fineEndDelay,
) {
  final arena = Arena();
  try {
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final durationNative = duration;
    final acqLabelNative = arena.copyText(acqLabel);
    final fineStartDelayNative = fineStartDelay;
    final fineEndDelayNative = fineEndDelay;
    final operationNative = arena<Pointer<Void>>();
    check(native.operationTriggerCountDistribution(portNative, clockNative, durationNative, acqLabelNative, fineStartDelayNative, fineEndDelayNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a constant output level, which holds until it is set again.
Operation operationVoltageOffset(double offsetPathI, double offsetPathQ, String? port, String? clock) {
  return Operation(runNow([], () => _operationVoltageOffset(offsetPathI, offsetPathQ, port, clock)));
}

int _operationVoltageOffset(double offsetPathI, double offsetPathQ, String? port, String? clock) {
  final arena = Arena();
  try {
    final offsetPathINative = offsetPathI;
    final offsetPathQNative = offsetPathQ;
    final portNative = arena.copyText(port);
    final clockNative = arena.copyText(clock);
    final operationNative = arena<Pointer<Void>>();
    check(native.operationVoltageOffset(offsetPathINative, offsetPathQNative, portNative, clockNative, operationNative));
    return operationNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*output` the output at `index`, from 0; they are in the order of their names as
/// strings. Its pointers are valid until the outputs are freed.
Output outputsGet(Outputs? outputs, int index_) {
  final outputsAddress = getAddress(outputs);
  return runNow([outputs], () => _outputsGet(outputsAddress, index_));
}

Output _outputsGet(int outputsAddress, int index_) {
  final arena = Arena();
  try {
    final outputsNative = Pointer<Void>.fromAddress(outputsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final outputNative = arena<native.Output>();
    check(native.outputsGet(outputsNative, indexNative, outputNative));
    return Output.read(outputNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many outputs there are.
int outputsGetCount(Outputs? outputs) {
  final outputsAddress = getAddress(outputs);
  return runNow([outputs], () => _outputsGetCount(outputsAddress));
}

int _outputsGetCount(int outputsAddress) {
  final arena = Arena();
  try {
    final outputsNative = Pointer<Void>.fromAddress(outputsAddress);
    final countNative = arena<Size>();
    check(native.outputsGetCount(outputsNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Reads what a program, and the files it includes, declare, without converting it.
///
/// `options` is null, or gives the files the program includes. `*json` becomes an object of
/// `qubit_registers` and `bit_registers` (each `name`, `size`, `is_global`),
/// `highest_hardware_qubit` (a number or null), `calibrations` (`name`, `qubits`,
/// `argument_count`, `has_result`), `externs` (`name`, `argument_count`) and `frames` (names).
/// Free it with
/// `qrace_control_free_string`.
Future<String?> qasmInspect(String? qasm, ConversionOptions? options) async {
  final optionsAddress = getAddress(options);
  return await runApart([options], () => _qasmInspect(qasm, optionsAddress));
}

String? _qasmInspect(String? qasm, int optionsAddress) {
  final arena = Arena();
  try {
    final qasmNative = arena.copyText(qasm);
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.qasmInspect(qasmNative, optionsNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Parses an OpenQASM 3 program.
///
/// `*json` becomes the syntax tree, in the shape of the Python package `openqasm3`: each node
/// an object with its type under `node`. Free it with `qrace_control_free_string`.
Future<String?> qasmParse(String? qasm) async {
  return await runApart([], () => _qasmParse(qasm));
}

String? _qasmParse(String? qasm) {
  final arena = Arena();
  try {
    final qasmNative = arena.copyText(qasm);
    final jsonNative = arena<Pointer<Char>>();
    check(native.qasmParse(qasmNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Arms the sequencers of prepared instructions, to be started by
/// `qrace_control_qblox_start_all_sequencers`. Anything still running on the cluster is stopped first,
/// and what the sequencers acquired before is cleared. Clusters joined by SYNQ play together
/// when each is armed before any is started.
Future<void> qbloxArm(QbloxCluster? cluster, ClusterInstructions? instructions) async {
  final clusterAddress = getAddress(cluster);
  final instructionsAddress = getAddress(instructions);
  return await runApart([cluster, instructions], () => _qbloxArm(clusterAddress, instructionsAddress));
}

void _qbloxArm(int clusterAddress, int instructionsAddress) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
  check(native.qbloxArm(clusterNative, instructionsNative));
}

/// Readies a sequencer to start. What it acquired before is kept until `delete_acquisition_data`.
Future<void> qbloxArmSequencer(QbloxCluster? cluster, int slot, int sequencer) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxArmSequencer(clusterAddress, slot, sequencer));
}

void _qbloxArmSequencer(int clusterAddress, int slot, int sequencer) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
  final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
  check(native.qbloxArmSequencer(clusterNative, slotNative, sequencerNative));
}

/// Empties the cluster's error queue. Fails with `QRACE_CONTROL_INSTRUMENT_ERROR` if it held anything.
Future<void> qbloxCheckErrorQueue(QbloxCluster? cluster) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxCheckErrorQueue(clusterAddress));
}

void _qbloxCheckErrorQueue(int clusterAddress) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  check(native.qbloxCheckErrorQueue(clusterNative));
}

/// Compiles a timed schedule for the Qblox clusters of a hardware configuration.
///
/// On success `*compiled` is a handle to free with `qrace_control_compiled_instructions_free`; on failure it
/// is null. `qrace_control_compiled_instructions_get_cluster` gives the instructions of each cluster.
Future<CompiledInstructions> qbloxCompile(TimedSchedule? schedule, HardwareConfig? hardware) async {
  final scheduleAddress = getAddress(schedule);
  final hardwareAddress = getAddress(hardware);
  return CompiledInstructions(await runApart([schedule, hardware], () => _qbloxCompile(scheduleAddress, hardwareAddress)));
}

int _qbloxCompile(int scheduleAddress, int hardwareAddress) {
  final arena = Arena();
  try {
    final scheduleNative = Pointer<Void>.fromAddress(scheduleAddress);
    final hardwareNative = Pointer<Void>.fromAddress(hardwareAddress);
    final compiledNative = arena<Pointer<Void>>();
    check(native.qbloxCompile(scheduleNative, hardwareNative, compiledNative));
    return compiledNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to 5025).
///
/// `timeout_ms` bounds the connection attempt and every later exchange with the cluster.
/// On success `*cluster` is a handle to close with `qrace_control_qblox_close`; on failure it is null.
Future<QbloxCluster> qbloxConnect(String? address, int timeoutMs) async {
  return QbloxCluster(await runApart([], () => _qbloxConnect(address, timeoutMs)));
}

int _qbloxConnect(String? address, int timeoutMs) {
  final arena = Arena();
  try {
    final addressNative = arena.copyText(address);
    final timeoutMsNative = checkRange(timeoutMs, 0, 0xFFFFFFFF, 'timeout_ms');
    final clusterNative = arena<Pointer<Void>>();
    check(native.qbloxConnect(addressNative, timeoutMsNative, clusterNative));
    return clusterNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Clears what a sequencer acquired, keeping its acquisitions.
Future<void> qbloxDeleteAcquisitionData(QbloxCluster? cluster, int slot, int sequencer) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxDeleteAcquisitionData(clusterAddress, slot, sequencer));
}

void _qbloxDeleteAcquisitionData(int clusterAddress, int slot, int sequencer) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
  final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
  check(native.qbloxDeleteAcquisitionData(clusterNative, slotNative, sequencerNative));
}

/// Writes to `*channels` the inputs a sequencer's acquisition paths are connected to, as
/// `qrace_control_qblox_get_channel_map` does for outputs. Readout modules only.
Future<Channels> qbloxGetAcquisitionChannelMap(QbloxCluster? cluster, int slot, int sequencer) async {
  final clusterAddress = getAddress(cluster);
  return Channels(await runApart([cluster], () => _qbloxGetAcquisitionChannelMap(clusterAddress, slot, sequencer)));
}

int _qbloxGetAcquisitionChannelMap(int clusterAddress, int slot, int sequencer) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
    final channelsNative = arena<Pointer<Void>>();
    check(native.qbloxGetAcquisitionChannelMap(clusterNative, slotNative, sequencerNative, channelsNative));
    return channelsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*acquisitions` a handle of everything a sequencer acquired, by acquisition name,
/// which `qrace_control_acquisitions_get_count` and `qrace_control_acquisitions_get` read as arrays. Free it with
/// `qrace_control_acquisitions_free`; on failure it is null.
Future<Acquisitions> qbloxGetAcquisitions(QbloxCluster? cluster, int slot, int sequencer) async {
  final clusterAddress = getAddress(cluster);
  return Acquisitions(await runApart([cluster], () => _qbloxGetAcquisitions(clusterAddress, slot, sequencer)));
}

int _qbloxGetAcquisitions(int clusterAddress, int slot, int sequencer) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
    final acquisitionsNative = arena<Pointer<Void>>();
    check(native.qbloxGetAcquisitions(clusterNative, slotNative, sequencerNative, acquisitionsNative));
    return acquisitionsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*channels` a handle of the outputs a sequencer's paths are connected to, which
/// `qrace_control_channels_get` reads. Free it with `qrace_control_channels_free`; on failure it is null.
Future<Channels> qbloxGetChannelMap(QbloxCluster? cluster, int slot, int sequencer) async {
  final clusterAddress = getAddress(cluster);
  return Channels(await runApart([cluster], () => _qbloxGetChannelMap(clusterAddress, slot, sequencer)));
}

int _qbloxGetChannelMap(int clusterAddress, int slot, int sequencer) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
    final channelsNative = arena<Pointer<Void>>();
    check(native.qbloxGetChannelMap(clusterNative, slotNative, sequencerNative, channelsNative));
    return channelsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*identity` what the cluster said it is when it was connected to. Its strings are
/// valid until the cluster is closed.
Future<Identity> qbloxGetIdentity(QbloxCluster? cluster) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxGetIdentity(clusterAddress));
}

Identity _qbloxGetIdentity(int clusterAddress) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final identityNative = arena<native.Identity>();
    check(native.qbloxGetIdentity(clusterNative, identityNative));
    return Identity.read(identityNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*json` the configuration of a channel of a QTM. Free it with `qrace_control_free_string`.
/// Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that is not a QTM.
Future<String?> qbloxGetIoChannelConfig(QbloxCluster? cluster, int slot, int channel) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxGetIoChannelConfig(clusterAddress, slot, channel));
}

String? _qbloxGetIoChannelConfig(int clusterAddress, int slot, int channel) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final channelNative = checkRange(channel, 0, 0xFFFFFFFF, 'channel');
    final jsonNative = arena<Pointer<Char>>();
    check(native.qbloxGetIoChannelConfig(clusterNative, slotNative, channelNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*json` what the scope of a channel of a QTM recorded since it was last read: a
/// JSON list of its level each nanosecond, or of `[kind, time]` for each event, as the
/// channel's `scope_mode` says. Free it with `qrace_control_free_string`.
Future<String?> qbloxGetIoChannelScopeData(QbloxCluster? cluster, int slot, int channel) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxGetIoChannelScopeData(clusterAddress, slot, channel));
}

String? _qbloxGetIoChannelScopeData(int clusterAddress, int slot, int channel) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final channelNative = checkRange(channel, 0, 0xFFFFFFFF, 'channel');
    final jsonNative = arena<Pointer<Char>>();
    check(native.qbloxGetIoChannelScopeData(clusterNative, slotNative, channelNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*module` the module at `index`, from 0, in the order of the slots. Its strings are
/// valid until the cluster is closed.
Future<Module> qbloxGetModule(QbloxCluster? cluster, int index_) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxGetModule(clusterAddress, index_));
}

Module _qbloxGetModule(int clusterAddress, int index_) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final moduleNative = arena<native.Module>();
    check(native.qbloxGetModule(clusterNative, indexNative, moduleNative));
    return Module.read(moduleNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many modules were in the cluster when it was connected to.
Future<int> qbloxGetModuleCount(QbloxCluster? cluster) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxGetModuleCount(clusterAddress));
}

int _qbloxGetModuleCount(int clusterAddress) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final countNative = arena<Size>();
    check(native.qbloxGetModuleCount(clusterNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes a setting of a module to `*value`. The parameters are those of
/// `qrace_control_qblox_set_module_parameter`.
Future<double> qbloxGetModuleParameter(
  QbloxCluster? cluster,
  int slot,
  ModuleParameter parameter,
  int index_,
) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxGetModuleParameter(clusterAddress, slot, parameter, index_));
}

double _qbloxGetModuleParameter(int clusterAddress, int slot, ModuleParameter parameter, int index_) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final parameterNative = parameter.value;
    final indexNative = checkRange(index_, 0, 0xFFFFFFFF, 'index');
    final valueNative = arena<Double>();
    check(native.qbloxGetModuleParameter(clusterNative, slotNative, parameterNative, indexNative, valueNative));
    return valueNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*results` a handle of what a run of the instructions measured, by acquisition
/// label, which `qrace_control_results_get_count` and `qrace_control_results_get` read as arrays. Call it after
/// `qrace_control_qblox_wait_done`. Free it with `qrace_control_results_free`; on failure it is null.
Future<Results> qbloxGetResults(QbloxCluster? cluster, ClusterInstructions? instructions) async {
  final clusterAddress = getAddress(cluster);
  final instructionsAddress = getAddress(instructions);
  return Results(await runApart([cluster, instructions], () => _qbloxGetResults(clusterAddress, instructionsAddress)));
}

int _qbloxGetResults(int clusterAddress, int instructionsAddress) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
    final resultsNative = arena<Pointer<Void>>();
    check(native.qbloxGetResults(clusterNative, instructionsNative, resultsNative));
    return resultsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*control` a handle to what stops the run of the cluster. Free it with
/// `qrace_control_run_control_free`; on failure it is null.
///
/// Ask for it before the run is waited for: the cluster is used by one thread at a time. The
/// control is then used from another thread.
Future<RunControl> qbloxGetRunControl(QbloxCluster? cluster) async {
  final clusterAddress = getAddress(cluster);
  return RunControl(await runApart([cluster], () => _qbloxGetRunControl(clusterAddress)));
}

int _qbloxGetRunControl(int clusterAddress) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final controlNative = arena<Pointer<Void>>();
    check(native.qbloxGetRunControl(clusterNative, controlNative));
    return controlNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*json` the configuration of a readout module's scope, which records raw input.
/// Free it with `qrace_control_free_string`. Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that does not
/// acquire.
Future<String?> qbloxGetScopeConfig(QbloxCluster? cluster, int slot) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxGetScopeConfig(clusterAddress, slot));
}

String? _qbloxGetScopeConfig(int clusterAddress, int slot) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final jsonNative = arena<Pointer<Char>>();
    check(native.qbloxGetScopeConfig(clusterNative, slotNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes the whole configuration of a sequencer to `*json`, as the cluster keeps it. Free it
/// with `qrace_control_free_string`.
Future<String?> qbloxGetSequencerConfig(QbloxCluster? cluster, int slot, int sequencer) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxGetSequencerConfig(clusterAddress, slot, sequencer));
}

String? _qbloxGetSequencerConfig(int clusterAddress, int slot, int sequencer) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
    final jsonNative = arena<Pointer<Char>>();
    check(native.qbloxGetSequencerConfig(clusterNative, slotNative, sequencerNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*report` a handle of a sequencer's status, state and flags, which
/// `qrace_control_sequencer_report_get` reads. Free it with `qrace_control_sequencer_report_free`; on failure it is
/// null.
Future<SequencerReport> qbloxGetSequencerStatus(QbloxCluster? cluster, int slot, int sequencer) async {
  final clusterAddress = getAddress(cluster);
  return SequencerReport(await runApart([cluster], () => _qbloxGetSequencerStatus(clusterAddress, slot, sequencer)));
}

int _qbloxGetSequencerStatus(int clusterAddress, int slot, int sequencer) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
    final reportNative = arena<Pointer<Void>>();
    check(native.qbloxGetSequencerStatus(clusterNative, slotNative, sequencerNative, reportNative));
    return reportNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Joins the bits of a register into one number for each repetition: bit `k` of the number is
/// what `register[k]` was measured as.
///
/// `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
/// them; arrays a kind of values does not use may be null. `register` is the name of a register of
/// bits, or of one bit. On success `*numbers` is a handle, which `qrace_control_numbers_get` reads, to free
/// with `qrace_control_numbers_free`; on failure it is null. A result whose enums are none of theirs, whose
/// kind of values its protocol and bin mode do not have, or whose label is given twice is
/// `QRACE_CONTROL_INVALID_INPUT`, as is what is not a bit of the register.
Future<Numbers> qbloxJoinBits(List<AcquisitionResult> results, String? register) async {
  return Numbers(await runApart([], () => _qbloxJoinBits(results, register)));
}

int _qbloxJoinBits(List<AcquisitionResult> results, String? register) {
  final arena = Arena();
  try {
    final resultsNative = AcquisitionResult.copyAll(results, arena);
    final countNative = getLength('count', [results.length]);
    final registerNative = arena.copyText(register);
    final numbersNative = arena<Pointer<Void>>();
    check(native.qbloxJoinBits(resultsNative, countNative, registerNative, numbersNative));
    return numbersNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Sets the cluster up to run one cluster's instructions: its settings, and each sequencer's
/// program, waveforms, weights and acquisitions.
Future<void> qbloxPrepare(QbloxCluster? cluster, ClusterInstructions? instructions) async {
  final clusterAddress = getAddress(cluster);
  final instructionsAddress = getAddress(instructions);
  return await runApart([cluster, instructions], () => _qbloxPrepare(clusterAddress, instructionsAddress));
}

void _qbloxPrepare(int clusterAddress, int instructionsAddress) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
  check(native.qbloxPrepare(clusterNative, instructionsNative));
}

/// Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
Future<void> qbloxSetAcquisitionChannelMap(
  QbloxCluster? cluster,
  int slot,
  int sequencer,
  ChannelMap map,
) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxSetAcquisitionChannelMap(clusterAddress, slot, sequencer, map));
}

void _qbloxSetAcquisitionChannelMap(int clusterAddress, int slot, int sequencer, ChannelMap map) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
    final mapNative = ChannelMap.copyAll([map], arena);
    check(native.qbloxSetAcquisitionChannelMap(clusterNative, slotNative, sequencerNative, mapNative));
  } finally {
    arena.freeAll();
  }
}

/// Connects a sequencer's paths to the module's outputs; a map of two empty lists disconnects it.
Future<void> qbloxSetChannelMap(QbloxCluster? cluster, int slot, int sequencer, ChannelMap map) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxSetChannelMap(clusterAddress, slot, sequencer, map));
}

void _qbloxSetChannelMap(int clusterAddress, int slot, int sequencer, ChannelMap map) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
    final mapNative = ChannelMap.copyAll([map], arena);
    check(native.qbloxSetChannelMap(clusterNative, slotNative, sequencerNative, mapNative));
  } finally {
    arena.freeAll();
  }
}

/// Sets a setting of a module that is one number. `index` says which output, input or oscillator
/// of the module.
Future<void> qbloxSetModuleParameter(
  QbloxCluster? cluster,
  int slot,
  ModuleParameter parameter,
  int index_,
  double value,
) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxSetModuleParameter(clusterAddress, slot, parameter, index_, value));
}

void _qbloxSetModuleParameter(
  int clusterAddress,
  int slot,
  ModuleParameter parameter,
  int index_,
  double value,
) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
  final parameterNative = parameter.value;
  final indexNative = checkRange(index_, 0, 0xFFFFFFFF, 'index');
  final valueNative = value;
  check(native.qbloxSetModuleParameter(clusterNative, slotNative, parameterNative, indexNative, valueNative));
}

/// Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
Future<void> qbloxSetReferenceSource(QbloxCluster? cluster, bool isInternal) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxSetReferenceSource(clusterAddress, isInternal));
}

void _qbloxSetReferenceSource(int clusterAddress, bool isInternal) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  final isInternalNative = isInternal;
  check(native.qbloxSetReferenceSource(clusterNative, isInternalNative));
}

/// Starts the sequencers of prepared instructions together: `qrace_control_qblox_arm`, then
/// `qrace_control_qblox_start_all_sequencers`.
Future<void> qbloxStart(QbloxCluster? cluster, ClusterInstructions? instructions) async {
  final clusterAddress = getAddress(cluster);
  final instructionsAddress = getAddress(instructions);
  return await runApart([cluster, instructions], () => _qbloxStart(clusterAddress, instructionsAddress));
}

void _qbloxStart(int clusterAddress, int instructionsAddress) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
  check(native.qbloxStart(clusterNative, instructionsNative));
}

/// Starts every armed sequencer of every module together.
Future<void> qbloxStartAllSequencers(QbloxCluster? cluster) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxStartAllSequencers(clusterAddress));
}

void _qbloxStartAllSequencers(int clusterAddress) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  check(native.qbloxStartAllSequencers(clusterNative));
}

/// Starts an armed sequencer.
Future<void> qbloxStartSequencer(QbloxCluster? cluster, int slot, int sequencer) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxStartSequencer(clusterAddress, slot, sequencer));
}

void _qbloxStartSequencer(int clusterAddress, int slot, int sequencer) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
  final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
  check(native.qbloxStartSequencer(clusterNative, slotNative, sequencerNative));
}

/// Stops every sequencer of every module, armed ones included.
Future<void> qbloxStopAllSequencers(QbloxCluster? cluster) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxStopAllSequencers(clusterAddress));
}

void _qbloxStopAllSequencers(int clusterAddress) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  check(native.qbloxStopAllSequencers(clusterNative));
}

/// Stops a sequencer.
Future<void> qbloxStopSequencer(QbloxCluster? cluster, int slot, int sequencer) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxStopSequencer(clusterAddress, slot, sequencer));
}

void _qbloxStopSequencer(int clusterAddress, int slot, int sequencer) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
  final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
  check(native.qbloxStopSequencer(clusterNative, slotNative, sequencerNative));
}

/// Moves the trace the module's scope recorded into the acquisition `name` of a sequencer, where
/// `qrace_control_qblox_get_acquisitions` finds it.
Future<void> qbloxStoreScopeAcquisition(QbloxCluster? cluster, int slot, int sequencer, String? name) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxStoreScopeAcquisition(clusterAddress, slot, sequencer, name));
}

void _qbloxStoreScopeAcquisition(int clusterAddress, int slot, int sequencer, String? name) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
    final nameNative = arena.copyText(name);
    check(native.qbloxStoreScopeAcquisition(clusterNative, slotNative, sequencerNative, nameNative));
  } finally {
    arena.freeAll();
  }
}

/// Sets some values of the configuration of a channel of a QTM and leaves the rest as it is.
/// `changes_json` is a JSON object from the name of a value, such as `out_mode`, to what to
/// set it to. Fails with `QRACE_CONTROL_INVALID_INPUT` if the configuration has no such value.
Future<void> qbloxUpdateIoChannelConfig(
  QbloxCluster? cluster,
  int slot,
  int channel,
  String? changesJson,
) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxUpdateIoChannelConfig(clusterAddress, slot, channel, changesJson));
}

void _qbloxUpdateIoChannelConfig(int clusterAddress, int slot, int channel, String? changesJson) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final channelNative = checkRange(channel, 0, 0xFFFFFFFF, 'channel');
    final changesJsonNative = arena.copyText(changesJson);
    check(native.qbloxUpdateIoChannelConfig(clusterNative, slotNative, channelNative, changesJsonNative));
  } finally {
    arena.freeAll();
  }
}

/// Sets some values of a scope's configuration, as `qrace_control_qblox_update_sequencer_config` does
/// for a sequencer.
Future<void> qbloxUpdateScopeConfig(QbloxCluster? cluster, int slot, String? changesJson) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxUpdateScopeConfig(clusterAddress, slot, changesJson));
}

void _qbloxUpdateScopeConfig(int clusterAddress, int slot, String? changesJson) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final changesJsonNative = arena.copyText(changesJson);
    check(native.qbloxUpdateScopeConfig(clusterNative, slotNative, changesJsonNative));
  } finally {
    arena.freeAll();
  }
}

/// Sets some values of a sequencer's configuration and leaves the rest as it is.
///
/// `changes_json` is an object: each key is a JSON pointer into the configuration, such as
/// `/awg/0/nco/freq_hz`, and its value is what to put there. Fails with `QRACE_CONTROL_INVALID_INPUT` if
/// the configuration has no such value.
Future<void> qbloxUpdateSequencerConfig(
  QbloxCluster? cluster,
  int slot,
  int sequencer,
  String? changesJson,
) async {
  final clusterAddress = getAddress(cluster);
  return await runApart([cluster], () => _qbloxUpdateSequencerConfig(clusterAddress, slot, sequencer, changesJson));
}

void _qbloxUpdateSequencerConfig(int clusterAddress, int slot, int sequencer, String? changesJson) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
    final changesJsonNative = arena.copyText(changesJson);
    check(native.qbloxUpdateSequencerConfig(clusterNative, slotNative, sequencerNative, changesJsonNative));
  } finally {
    arena.freeAll();
  }
}

/// Replaces the sequence of a sequencer.
Future<void> qbloxUploadSequence(QbloxCluster? cluster, int slot, int sequencer, Sequence? sequence) async {
  final clusterAddress = getAddress(cluster);
  final sequenceAddress = getAddress(sequence);
  return await runApart([cluster, sequence], () => _qbloxUploadSequence(clusterAddress, slot, sequencer, sequenceAddress));
}

void _qbloxUploadSequence(int clusterAddress, int slot, int sequencer, int sequenceAddress) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
  final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
  final sequenceNative = Pointer<Void>.fromAddress(sequenceAddress);
  check(native.qbloxUploadSequence(clusterNative, slotNative, sequencerNative, sequenceNative));
}

/// Waits until every sequencer of the instructions has stopped. Fails with `QRACE_CONTROL_TIMEOUT`
/// if one is still running after `timeout_ms`, with `QRACE_CONTROL_INSTRUMENT_ERROR` if one stopped on an
/// error, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
Future<void> qbloxWaitDone(QbloxCluster? cluster, ClusterInstructions? instructions, int timeoutMs) async {
  final clusterAddress = getAddress(cluster);
  final instructionsAddress = getAddress(instructions);
  return await runApart([cluster, instructions], () => _qbloxWaitDone(clusterAddress, instructionsAddress, timeoutMs));
}

void _qbloxWaitDone(int clusterAddress, int instructionsAddress, int timeoutMs) {
  final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
  final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
  final timeoutMsNative = checkRange(timeoutMs, 0, 0xFFFFFFFF, 'timeout_ms');
  check(native.qbloxWaitDone(clusterNative, instructionsNative, timeoutMsNative));
}

/// Waits until a sequencer is no longer running, then writes its status to `*report` as
/// `qrace_control_qblox_get_sequencer_status` does. Fails with `QRACE_CONTROL_TIMEOUT` if it is still running after
/// `timeout_ms`, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
Future<SequencerReport> qbloxWaitForSequencer(
  QbloxCluster? cluster,
  int slot,
  int sequencer,
  int timeoutMs,
) async {
  final clusterAddress = getAddress(cluster);
  return SequencerReport(await runApart([cluster], () => _qbloxWaitForSequencer(clusterAddress, slot, sequencer, timeoutMs)));
}

int _qbloxWaitForSequencer(int clusterAddress, int slot, int sequencer, int timeoutMs) {
  final arena = Arena();
  try {
    final clusterNative = Pointer<Void>.fromAddress(clusterAddress);
    final slotNative = checkRange(slot, 0, 0xFFFFFFFF, 'slot');
    final sequencerNative = checkRange(sequencer, 0, 0xFFFFFFFF, 'sequencer');
    final timeoutMsNative = checkRange(timeoutMs, 0, 0xFFFFFFFF, 'timeout_ms');
    final reportNative = arena<Pointer<Void>>();
    check(native.qbloxWaitForSequencer(clusterNative, slotNative, sequencerNative, timeoutMsNative, reportNative));
    return reportNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*is_ramping` whether a call that ramps is under way on the rack: a set of a DAC
/// that has a ramp, or `qrace_control_spi_rack_set_dacs_zero`.
bool rampControlIsRamping(RampControl? control) {
  final controlAddress = getAddress(control);
  return runNow([control], () => _rampControlIsRamping(controlAddress));
}

bool _rampControlIsRamping(int controlAddress) {
  final arena = Arena();
  try {
    final controlNative = Pointer<Void>.fromAddress(controlAddress);
    final isRampingNative = arena<Bool>();
    check(native.rampControlIsRamping(controlNative, isRampingNative));
    return isRampingNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Stops the ramp that is under way on the rack, if one is: its DAC stays at the step it is
/// on, and the call that ramps returns `QRACE_CONTROL_STOPPED`. `qrace_control_spi_rack_set_dacs_zero` is stopped
/// as a whole. Does nothing if no ramp is under way.
void rampControlStop(RampControl? control) {
  final controlAddress = getAddress(control);
  return runNow([control], () => _rampControlStop(controlAddress));
}

void _rampControlStop(int controlAddress) {
  final controlNative = Pointer<Void>.fromAddress(controlAddress);
  check(native.rampControlStop(controlNative));
}

/// Writes to `*result` what the acquisition label at `index`, from 0, measured; the labels are
/// in their order as strings. Its pointers are valid until the results are freed.
AcquisitionResult resultsGet(Results? results, int index_) {
  final resultsAddress = getAddress(results);
  return runNow([results], () => _resultsGet(resultsAddress, index_));
}

AcquisitionResult _resultsGet(int resultsAddress, int index_) {
  final arena = Arena();
  try {
    final resultsNative = Pointer<Void>.fromAddress(resultsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final resultNative = arena<native.AcquisitionResult>();
    check(native.resultsGet(resultsNative, indexNative, resultNative));
    return AcquisitionResult.read(resultNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many acquisition labels the results hold.
int resultsGetCount(Results? results) {
  final resultsAddress = getAddress(results);
  return runNow([results], () => _resultsGetCount(resultsAddress));
}

int _resultsGetCount(int resultsAddress) {
  final arena = Arena();
  try {
    final resultsNative = Pointer<Void>.fromAddress(resultsAddress);
    final countNative = arena<Size>();
    check(native.resultsGetCount(resultsNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Stops the run that was armed last: the call that waits for it stops every sequencer of the
/// cluster and returns `QRACE_CONTROL_STOPPED`, and so does one that waits for it later. The next run is
/// not stopped.
void runControlStop(RunControl? control) {
  final controlAddress = getAddress(control);
  return runNow([control], () => _runControlStop(controlAddress));
}

void _runControlStop(int controlAddress) {
  final controlNative = Pointer<Void>.fromAddress(controlAddress);
  check(native.runControlStop(controlNative));
}

/// Adds an operation where `placement` says, or, if it is null, where the one before it ends.
/// `constraints` are more places it may go. The operation is copied. The placement is checked
/// here: a label another operation has is `QRACE_CONTROL_INVALID_INPUT`. That each label it is placed
/// against is one an operation has is checked when the schedule is built.
void scheduleBuilderAdd(
  ScheduleBuilder? builder,
  Operation? operation,
  Placement? placement,
  List<TimingConstraint> constraints,
) {
  final builderAddress = getAddress(builder);
  final operationAddress = getAddress(operation);
  return runNow([builder, operation], () => _scheduleBuilderAdd(builderAddress, operationAddress, placement, constraints));
}

void _scheduleBuilderAdd(
  int builderAddress,
  int operationAddress,
  Placement? placement,
  List<TimingConstraint> constraints,
) {
  final arena = Arena();
  try {
    final builderNative = Pointer<Void>.fromAddress(builderAddress);
    final operationNative = Pointer<Void>.fromAddress(operationAddress);
    final placementNative = Placement.copyAll([?placement], arena);
    final constraintsNative = TimingConstraint.copyAll(constraints, arena);
    final constraintCountNative = getLength('constraint_count', [constraints.length]);
    check(native.scheduleBuilderAdd(builderNative, operationNative, placementNative, constraintsNative, constraintCountNative));
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*schedule` the schedule of the operations added so far, checked. The builder is
/// left as it is, to add to and build again.
///
/// On success `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
Schedule scheduleBuilderBuild(ScheduleBuilder? builder) {
  final builderAddress = getAddress(builder);
  return Schedule(runNow([builder], () => _scheduleBuilderBuild(builderAddress)));
}

int _scheduleBuilderBuild(int builderAddress) {
  final arena = Arena();
  try {
    final builderNative = Pointer<Void>.fromAddress(builderAddress);
    final scheduleNative = arena<Pointer<Void>>();
    check(native.scheduleBuilderBuild(builderNative, scheduleNative));
    return scheduleNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Starts a schedule called `name`, which may be null for none, run `repetitions` times.
///
/// On success `*builder` is a handle to free with `qrace_control_schedule_builder_free`; on failure it is
/// null.
ScheduleBuilder scheduleBuilderNew(String? name, int repetitions) {
  return ScheduleBuilder(runNow([], () => _scheduleBuilderNew(name, repetitions)));
}

int _scheduleBuilderNew(String? name, int repetitions) {
  final arena = Arena();
  try {
    final nameNative = arena.copyText(name);
    final repetitionsNative = checkRange(repetitions, 0, 0xFFFFFFFF, 'repetitions');
    final builderNative = arena<Pointer<Void>>();
    check(native.scheduleBuilderNew(nameNative, repetitionsNative, builderNative));
    return builderNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Gives a clock the frequency the schedule runs it at, in hertz, in place of the device
/// configuration's.
void scheduleBuilderSetClock(ScheduleBuilder? builder, String? clock, double frequency) {
  final builderAddress = getAddress(builder);
  return runNow([builder], () => _scheduleBuilderSetClock(builderAddress, clock, frequency));
}

void _scheduleBuilderSetClock(int builderAddress, String? clock, double frequency) {
  final arena = Arena();
  try {
    final builderNative = Pointer<Void>.fromAddress(builderAddress);
    final clockNative = arena.copyText(clock);
    final frequencyNative = frequency;
    check(native.scheduleBuilderSetClock(builderNative, clockNative, frequencyNative));
  } finally {
    arena.freeAll();
  }
}

/// Gives the schedule a length, in seconds: its operations end within it, and what follows it
/// waits for all of it.
void scheduleBuilderSetDuration(ScheduleBuilder? builder, double duration) {
  final builderAddress = getAddress(builder);
  return runNow([builder], () => _scheduleBuilderSetDuration(builderAddress, duration));
}

void _scheduleBuilderSetDuration(int builderAddress, double duration) {
  final builderNative = Pointer<Void>.fromAddress(builderAddress);
  final durationNative = duration;
  check(native.scheduleBuilderSetDuration(builderNative, durationNative));
}

/// Reads a schedule of gates and pulse-level operations from JSON: `name`, `repetitions`,
/// `clocks` and `operations`. Free it with `qrace_control_schedule_free`.
Schedule scheduleRead(String? text, Format format) {
  return Schedule(runNow([], () => _scheduleRead(text, format)));
}

int _scheduleRead(String? text, Format format) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final formatNative = format.value;
    final scheduleNative = arena<Pointer<Void>>();
    check(native.scheduleRead(textNative, formatNative, scheduleNative));
    return scheduleNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes a schedule to `*json`. Free it with `qrace_control_free_string`.
String? scheduleToJson(Schedule? schedule) {
  final scheduleAddress = getAddress(schedule);
  return runNow([schedule], () => _scheduleToJson(scheduleAddress));
}

String? _scheduleToJson(int scheduleAddress) {
  final arena = Arena();
  try {
    final scheduleNative = Pointer<Void>.fromAddress(scheduleAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.scheduleToJson(scheduleNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Makes a copy of a schedule that is run `repetitions` times, at least once. On success
/// `*repeated` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
Schedule scheduleWithRepetitions(Schedule? schedule, int repetitions) {
  final scheduleAddress = getAddress(schedule);
  return Schedule(runNow([schedule], () => _scheduleWithRepetitions(scheduleAddress, repetitions)));
}

int _scheduleWithRepetitions(int scheduleAddress, int repetitions) {
  final arena = Arena();
  try {
    final scheduleNative = Pointer<Void>.fromAddress(scheduleAddress);
    final repetitionsNative = checkRange(repetitions, 0, 0xFFFFFFFF, 'repetitions');
    final repeatedNative = arena<Pointer<Void>>();
    check(native.scheduleWithRepetitions(scheduleNative, repetitionsNative, repeatedNative));
    return repeatedNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a sequence of a Q1ASM program, its waveforms, its weights and its acquisitions, which
/// `qrace_control_qblox_upload_sequence` takes. All of them are copied. An array with a count of 0 may be
/// null.
///
/// On success `*sequence` is a handle to free with `qrace_control_sequence_free`; on failure it is null. A
/// program that is not ASCII or too long, a name a cluster cannot hold or that is given twice, and
/// a sample outside -1 to 1 are `QRACE_CONTROL_INVALID_INPUT`.
Sequence sequenceNew(
  String? program,
  List<Waveform> waveforms,
  List<Waveform> weights,
  List<AcquisitionSpec> acquisitions,
) {
  return Sequence(runNow([], () => _sequenceNew(program, waveforms, weights, acquisitions)));
}

int _sequenceNew(
  String? program,
  List<Waveform> waveforms,
  List<Waveform> weights,
  List<AcquisitionSpec> acquisitions,
) {
  final arena = Arena();
  try {
    final programNative = arena.copyText(program);
    final waveformsNative = Waveform.copyAll(waveforms, arena);
    final waveformCountNative = getLength('waveform_count', [waveforms.length]);
    final weightsNative = Waveform.copyAll(weights, arena);
    final weightCountNative = getLength('weight_count', [weights.length]);
    final acquisitionsNative = AcquisitionSpec.copyAll(acquisitions, arena);
    final acquisitionCountNative = getLength('acquisition_count', [acquisitions.length]);
    final sequenceNative = arena<Pointer<Void>>();
    check(native.sequenceNew(programNative, waveformsNative, waveformCountNative, weightsNative, weightCountNative, acquisitionsNative, acquisitionCountNative, sequenceNative));
    return sequenceNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Reads what a sequencer runs from JSON, in the layout of qblox-instruments' sequence files:
/// `program`, and `waveforms`, `weights` and `acquisitions` by name, each of which may be left
/// out; one that is `null` counts as left out. It is checked as `qrace_control_sequence_new` checks it. An attribute a sequence lacks, a name that
/// is given twice and a list where an object belongs are refused. Free it with
/// `qrace_control_sequence_free`.
Sequence sequenceRead(String? text, Format format) {
  return Sequence(runNow([], () => _sequenceRead(text, format)));
}

int _sequenceRead(String? text, Format format) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final formatNative = format.value;
    final sequenceNative = arena<Pointer<Void>>();
    check(native.sequenceRead(textNative, formatNative, sequenceNative));
    return sequenceNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*status` the status a report holds. Its pointers are valid until the report is
/// freed.
SequencerStatus sequencerReportGet(SequencerReport? report) {
  final reportAddress = getAddress(report);
  return runNow([report], () => _sequencerReportGet(reportAddress));
}

SequencerStatus _sequencerReportGet(int reportAddress) {
  final arena = Arena();
  try {
    final reportNative = Pointer<Void>.fromAddress(reportAddress);
    final statusNative = arena<native.SequencerStatus>();
    check(native.sequencerReportGet(reportNative, statusNative));
    return SequencerStatus.read(statusNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Adds the couplers of an SPI configuration, to set the current of each by its name: the S4g that
/// each is on, unless it was added before, and the ramp of its DAC. Nothing that the rack outputs
/// changes. `spi_config` is the text of an `spi_config.toml`, which qrace-tuner reads too.
Future<void> spiRackAddCouplers(SpiRack? rack, String? spiConfig) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackAddCouplers(rackAddress, spiConfig));
}

void _spiRackAddCouplers(int rackAddress, String? spiConfig) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final spiConfigNative = arena.copyText(spiConfig);
    check(native.spiRackAddCouplers(rackNative, spiConfigNative));
  } finally {
    arena.freeAll();
  }
}

/// Says that the module at `address`, 1 to 15, is of `module_type`, and reads its DACs.
/// Nothing they output changes. A module is added before its DACs are used.
Future<void> spiRackAddSpiModule(SpiRack? rack, int address, SpiModuleType moduleType) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackAddSpiModule(rackAddress, address, moduleType));
}

void _spiRackAddSpiModule(int rackAddress, int address, SpiModuleType moduleType) {
  final rackNative = Pointer<Void>.fromAddress(rackAddress);
  final addressNative = checkRange(address, 0, 0xFF, 'address');
  final moduleTypeNative = moduleType.value;
  check(native.spiRackAddSpiModule(rackNative, addressNative, moduleTypeNative));
}

/// Makes a DAC go to each new value at once, which is how a DAC starts.
Future<void> spiRackClearRamp(SpiRack? rack, int module, int dac) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackClearRamp(rackAddress, module, dac));
}

void _spiRackClearRamp(int rackAddress, int module, int dac) {
  final rackNative = Pointer<Void>.fromAddress(rackAddress);
  final moduleNative = checkRange(module, 0, 0xFF, 'module');
  final dacNative = checkRange(dac, 0, 0xFF, 'dac');
  check(native.spiRackClearRamp(rackNative, moduleNative, dacNative));
}

/// Opens the serial port of an SPI rack's controller, such as `/dev/ttyACM0` or `COM4`, and
/// unlocks the rack. A port that starts with `socket://`, as `socket://127.0.0.1:5026` does, is
/// the TCP socket of an emulated rack.
///
/// `timeout_ms` is how long the rack has to answer anything asked of it. On success `*rack` is a
/// handle to close with `qrace_control_spi_rack_close`; on failure it is null.
Future<SpiRack> spiRackConnect(String? port, int timeoutMs) async {
  return SpiRack(await runApart([], () => _spiRackConnect(port, timeoutMs)));
}

int _spiRackConnect(String? port, int timeoutMs) {
  final arena = Arena();
  try {
    final portNative = arena.copyText(port);
    final timeoutMsNative = checkRange(timeoutMs, 0, 0xFFFFFFFF, 'timeout_ms');
    final rackNative = arena<Pointer<Void>>();
    check(native.spiRackConnect(portNative, timeoutMsNative, rackNative));
    return rackNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes the positive and the negative battery voltage, in volts, to `*positive` and
/// `*negative`.
Future<({double positive, double negative})> spiRackGetBatteryVoltages(SpiRack? rack) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackGetBatteryVoltages(rackAddress));
}

({double positive, double negative}) _spiRackGetBatteryVoltages(int rackAddress) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final positiveNative = arena<Double>();
    final negativeNative = arena<Double>();
    check(native.spiRackGetBatteryVoltages(rackNative, positiveNative, negativeNative));
    return (positive: positiveNative.value, negative: negativeNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes the current, in amperes, that biases a coupler to `*current`.
Future<double> spiRackGetCouplerCurrent(SpiRack? rack, String? coupler) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackGetCouplerCurrent(rackAddress, coupler));
}

double _spiRackGetCouplerCurrent(int rackAddress, String? coupler) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final couplerNative = arena.copyText(coupler);
    final currentNative = arena<Double>();
    check(native.spiRackGetCouplerCurrent(rackNative, couplerNative, currentNative));
    return currentNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes the current, in amperes, that a DAC of an S4g outputs to `*current`.
Future<double> spiRackGetCurrent(SpiRack? rack, int module, int dac) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackGetCurrent(rackAddress, module, dac));
}

double _spiRackGetCurrent(int rackAddress, int module, int dac) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final moduleNative = checkRange(module, 0, 0xFF, 'module');
    final dacNative = checkRange(dac, 0, 0xFF, 'dac');
    final currentNative = arena<Double>();
    check(native.spiRackGetCurrent(rackNative, moduleNative, dacNative, currentNative));
    return currentNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes the firmware version of the controller to `*text`, as plain text. Free it with
/// `qrace_control_free_string`.
Future<String?> spiRackGetFirmwareVersion(SpiRack? rack) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackGetFirmwareVersion(rackAddress));
}

String? _spiRackGetFirmwareVersion(int rackAddress) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final textNative = arena<Pointer<Char>>();
    check(native.spiRackGetFirmwareVersion(rackNative, textNative));
    return takeText(textNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes the modules that were added to `*modules`.
Future<SpiModules> spiRackGetModules(SpiRack? rack) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackGetModules(rackAddress));
}

SpiModules _spiRackGetModules(int rackAddress) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final modulesNative = arena<native.SpiModules>();
    check(native.spiRackGetModules(rackNative, modulesNative));
    return SpiModules.read(modulesNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes the ramp of a DAC to `*rate` and `*max_step`; both are 0 for a DAC with no ramp.
Future<({double rate, double maxStep})> spiRackGetRamp(SpiRack? rack, int module, int dac) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackGetRamp(rackAddress, module, dac));
}

({double rate, double maxStep}) _spiRackGetRamp(int rackAddress, int module, int dac) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final moduleNative = checkRange(module, 0, 0xFF, 'module');
    final dacNative = checkRange(dac, 0, 0xFF, 'dac');
    final rateNative = arena<Double>();
    final maxStepNative = arena<Double>();
    check(native.spiRackGetRamp(rackNative, moduleNative, dacNative, rateNative, maxStepNative));
    return (rate: rateNative.value, maxStep: maxStepNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes a handle to what stops the ramps of a rack to `*control`. Free it with
/// `qrace_control_ramp_control_free`; on failure it is null.
///
/// Ask for it before a ramp starts: the rack is used by one thread at a time, and a ramp
/// holds it until it is done. The control is then used from another thread.
Future<RampControl> spiRackGetRampControl(SpiRack? rack) async {
  final rackAddress = getAddress(rack);
  return RampControl(await runApart([rack], () => _spiRackGetRampControl(rackAddress)));
}

int _spiRackGetRampControl(int rackAddress) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final controlNative = arena<Pointer<Void>>();
    check(native.spiRackGetRampControl(rackNative, controlNative));
    return controlNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes the span of a DAC to `*span`.
Future<Span> spiRackGetSpan(SpiRack? rack, int module, int dac) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackGetSpan(rackAddress, module, dac));
}

Span _spiRackGetSpan(int rackAddress, int module, int dac) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final moduleNative = checkRange(module, 0, 0xFF, 'module');
    final dacNative = checkRange(dac, 0, 0xFF, 'dac');
    final spanNative = arena<Int32>();
    check(native.spiRackGetSpan(rackNative, moduleNative, dacNative, spanNative));
    return Span.read(spanNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes the smallest change a DAC makes in its span, in amperes or volts, to `*stepsize`.
Future<double> spiRackGetStepsize(SpiRack? rack, int module, int dac) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackGetStepsize(rackAddress, module, dac));
}

double _spiRackGetStepsize(int rackAddress, int module, int dac) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final moduleNative = checkRange(module, 0, 0xFF, 'module');
    final dacNative = checkRange(dac, 0, 0xFF, 'dac');
    final stepsizeNative = arena<Double>();
    check(native.spiRackGetStepsize(rackNative, moduleNative, dacNative, stepsizeNative));
    return stepsizeNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes the temperature of the controller, in degrees Celsius, to `*temperature`.
Future<double> spiRackGetTemperature(SpiRack? rack) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackGetTemperature(rackAddress));
}

double _spiRackGetTemperature(int rackAddress) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final temperatureNative = arena<Double>();
    check(native.spiRackGetTemperature(rackNative, temperatureNative));
    return temperatureNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes the voltage, in volts, that a DAC of a D5a outputs to `*voltage`.
Future<double> spiRackGetVoltage(SpiRack? rack, int module, int dac) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackGetVoltage(rackAddress, module, dac));
}

double _spiRackGetVoltage(int rackAddress, int module, int dac) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final moduleNative = checkRange(module, 0, 0xFF, 'module');
    final dacNative = checkRange(dac, 0, 0xFF, 'dac');
    final voltageNative = arena<Double>();
    check(native.spiRackGetVoltage(rackNative, moduleNative, dacNative, voltageNative));
    return voltageNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Sets the current, in amperes, that biases a coupler. It must be within the coupler's
/// `max_current`, either way. This returns when the coupler's ramp is done.
Future<void> spiRackSetCouplerCurrent(SpiRack? rack, String? coupler, double current) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackSetCouplerCurrent(rackAddress, coupler, current));
}

void _spiRackSetCouplerCurrent(int rackAddress, String? coupler, double current) {
  final arena = Arena();
  try {
    final rackNative = Pointer<Void>.fromAddress(rackAddress);
    final couplerNative = arena.copyText(coupler);
    final currentNative = current;
    check(native.spiRackSetCouplerCurrent(rackNative, couplerNative, currentNative));
  } finally {
    arena.freeAll();
  }
}

/// Sets the current, in amperes, that DAC `dac` of the S4g at address `module` outputs. It
/// must be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is
/// done.
Future<void> spiRackSetCurrent(SpiRack? rack, int module, int dac, double current) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackSetCurrent(rackAddress, module, dac, current));
}

void _spiRackSetCurrent(int rackAddress, int module, int dac, double current) {
  final rackNative = Pointer<Void>.fromAddress(rackAddress);
  final moduleNative = checkRange(module, 0, 0xFF, 'module');
  final dacNative = checkRange(dac, 0, 0xFF, 'dac');
  final currentNative = current;
  check(native.spiRackSetCurrent(rackNative, moduleNative, dacNative, currentNative));
}

/// Sets every DAC of every module that was added to 0, each by its ramp if it has one.
Future<void> spiRackSetDacsZero(SpiRack? rack) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackSetDacsZero(rackAddress));
}

void _spiRackSetDacsZero(int rackAddress) {
  final rackNative = Pointer<Void>.fromAddress(rackAddress);
  check(native.spiRackSetDacsZero(rackNative));
}

/// Makes a DAC go to each new value in steps of at most `max_step`, in amperes or volts, at
/// `rate`, in amperes or volts a second. Both are above 0. A rate that takes more than a day
/// to cross the widest span of the module is taken for a mistake, and refused.
Future<void> spiRackSetRamp(SpiRack? rack, int module, int dac, double rate, double maxStep) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackSetRamp(rackAddress, module, dac, rate, maxStep));
}

void _spiRackSetRamp(int rackAddress, int module, int dac, double rate, double maxStep) {
  final rackNative = Pointer<Void>.fromAddress(rackAddress);
  final moduleNative = checkRange(module, 0, 0xFF, 'module');
  final dacNative = checkRange(dac, 0, 0xFF, 'dac');
  final rateNative = rate;
  final maxStepNative = maxStep;
  check(native.spiRackSetRamp(rackNative, moduleNative, dacNative, rateNative, maxStepNative));
}

/// Changes the span of a DAC to `span`, keeping what it outputs. Fails if the span does not
/// hold that.
Future<void> spiRackSetSpan(SpiRack? rack, int module, int dac, Span span) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackSetSpan(rackAddress, module, dac, span));
}

void _spiRackSetSpan(int rackAddress, int module, int dac, Span span) {
  final rackNative = Pointer<Void>.fromAddress(rackAddress);
  final moduleNative = checkRange(module, 0, 0xFF, 'module');
  final dacNative = checkRange(dac, 0, 0xFF, 'dac');
  final spanNative = span.value;
  check(native.spiRackSetSpan(rackNative, moduleNative, dacNative, spanNative));
}

/// Sets the voltage, in volts, that DAC `dac` of the D5a at address `module` outputs. It must
/// be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is done.
Future<void> spiRackSetVoltage(SpiRack? rack, int module, int dac, double voltage) async {
  final rackAddress = getAddress(rack);
  return await runApart([rack], () => _spiRackSetVoltage(rackAddress, module, dac, voltage));
}

void _spiRackSetVoltage(int rackAddress, int module, int dac, double voltage) {
  final rackNative = Pointer<Void>.fromAddress(rackAddress);
  final moduleNative = checkRange(module, 0, 0xFF, 'module');
  final dacNative = checkRange(dac, 0, 0xFF, 'dac');
  final voltageNative = voltage;
  check(native.spiRackSetVoltage(rackNative, moduleNative, dacNative, voltageNative));
}

/// Reads a timed schedule from JSON. Free it with `qrace_control_timed_schedule_free`.
TimedSchedule timedScheduleRead(String? text, Format format) {
  return TimedSchedule(runNow([], () => _timedScheduleRead(text, format)));
}

int _timedScheduleRead(String? text, Format format) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final formatNative = format.value;
    final scheduleNative = arena<Pointer<Void>>();
    check(native.timedScheduleRead(textNative, formatNative, scheduleNative));
    return scheduleNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes a timed schedule to `*json`. Free it with `qrace_control_free_string`.
String? timedScheduleToJson(TimedSchedule? schedule) {
  final scheduleAddress = getAddress(schedule);
  return runNow([schedule], () => _timedScheduleToJson(scheduleAddress));
}

String? _timedScheduleToJson(int scheduleAddress) {
  final arena = Arena();
  try {
    final scheduleNative = Pointer<Void>.fromAddress(scheduleAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.timedScheduleToJson(scheduleNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

