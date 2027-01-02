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
const version = '2027.1.9';

void check(int status) {
  if (status == 0) {
    return;
  }
  throw makeLibraryError(
    Status.read(status),
    readText(native.lastErrorMessage()) ?? '',
    0,
    0,
    null,
  );
}

String? takeText(Pointer<Char> text) {
  try {
    return readText(text);
  } finally {
    native.freeString(text);
  }
}

/// Analyses a dataset for one element, with no instrument, and gives what it found: fits the caller frees
/// with `qrace_tuner_fits_free`.
Future<Fits> analyse(String? node, Dataset? dataset, String? element) async {
  final datasetAddress = getAddress(dataset);
  return Fits(await runApart([dataset], () => _analyse(node, datasetAddress, element)));
}

int _analyse(String? node, int datasetAddress, String? element) {
  final arena = Arena();
  try {
    final nodeNative = arena.copyText(node);
    final datasetNative = Pointer<Void>.fromAddress(datasetAddress);
    final elementNative = arena.copyText(element);
    final fitsNative = arena<Pointer<Void>>();
    check(native.analyse(nodeNative, datasetNative, elementNative, fitsNative));
    return fitsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*attributes` what the dataset was run with, a JSON object. It is the dataset's: do not free it.
String? datasetGetAttributes(Dataset? dataset) {
  final datasetAddress = getAddress(dataset);
  return runNow([dataset], () => _datasetGetAttributes(datasetAddress));
}

String? _datasetGetAttributes(int datasetAddress) {
  final arena = Arena();
  try {
    final datasetNative = Pointer<Void>.fromAddress(datasetAddress);
    final attributesNative = arena<Pointer<Char>>();
    check(native.datasetGetAttributes(datasetNative, attributesNative));
    return readText(attributesNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*axis` the axis at `index`, from 0, in the order of their names.
Axis datasetGetAxis(Dataset? dataset, int index_) {
  final datasetAddress = getAddress(dataset);
  return runNow([dataset], () => _datasetGetAxis(datasetAddress, index_));
}

Axis _datasetGetAxis(int datasetAddress, int index_) {
  final arena = Arena();
  try {
    final datasetNative = Pointer<Void>.fromAddress(datasetAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final axisNative = arena<native.Axis>();
    check(native.datasetGetAxis(datasetNative, indexNative, axisNative));
    return Axis.read(axisNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many axes the dataset has.
int datasetGetAxisCount(Dataset? dataset) {
  final datasetAddress = getAddress(dataset);
  return runNow([dataset], () => _datasetGetAxisCount(datasetAddress));
}

int _datasetGetAxisCount(int datasetAddress) {
  final arena = Arena();
  try {
    final datasetNative = Pointer<Void>.fromAddress(datasetAddress);
    final countNative = arena<Size>();
    check(native.datasetGetAxisCount(datasetNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*variable` the variable at `index`, from 0, in the order of their names.
Variable datasetGetVariable(Dataset? dataset, int index_) {
  final datasetAddress = getAddress(dataset);
  return runNow([dataset], () => _datasetGetVariable(datasetAddress, index_));
}

Variable _datasetGetVariable(int datasetAddress, int index_) {
  final arena = Arena();
  try {
    final datasetNative = Pointer<Void>.fromAddress(datasetAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final variableNative = arena<native.Variable>();
    check(native.datasetGetVariable(datasetNative, indexNative, variableNative));
    return Variable.read(variableNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many variables the dataset has.
int datasetGetVariableCount(Dataset? dataset) {
  final datasetAddress = getAddress(dataset);
  return runNow([dataset], () => _datasetGetVariableCount(datasetAddress));
}

int _datasetGetVariableCount(int datasetAddress) {
  final arena = Arena();
  try {
    final datasetNative = Pointer<Void>.fromAddress(datasetAddress);
    final countNative = arena<Size>();
    check(native.datasetGetVariableCount(datasetNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Reads the dataset recorded in the folder at `path`, as a session with an output writes it. It is the
/// caller's, to free with `qrace_tuner_dataset_free`.
Future<Dataset> datasetRead(String? path) async {
  return Dataset(await runApart([], () => _datasetRead(path)));
}

int _datasetRead(String? path) {
  final arena = Arena();
  try {
    final pathNative = arena.copyText(path);
    final datasetNative = arena<Pointer<Void>>();
    check(native.datasetRead(pathNative, datasetNative));
    return datasetNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Reads a device configuration from TOML or JSON text, and checks it.
///
/// On success `*config` is a handle to free with `qrace_tuner_device_config_free`; on failure it is null.
/// Text that is not a device configuration, or a format it is not read from, is `QRACE_TUNER_INVALID_INPUT`.
DeviceConfig deviceConfigRead(String? text, QraceControlFormat format) {
  return DeviceConfig(runNow([], () => _deviceConfigRead(text, format)));
}

int _deviceConfigRead(String? text, QraceControlFormat format) {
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

/// Writes a device configuration to `*json`, each element with its `all` section under it. Free it with
/// `qrace_tuner_free_string`.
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

/// Reads a device state from JSON, as a run's `results.json`, or TOML text, and checks it: its elements'
/// values, and each status `calibrated` or `not_calibrated`. Free it with `qrace_tuner_device_state_free`.
DeviceState deviceStateRead(String? text, QraceControlFormat format) {
  return DeviceState(runNow([], () => _deviceStateRead(text, format)));
}

int _deviceStateRead(String? text, QraceControlFormat format) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final formatNative = format.value;
    final stateNative = arena<Pointer<Void>>();
    check(native.deviceStateRead(textNative, formatNative, stateNative));
    return stateNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes a device state to `*toml` as a calibration seed file, `calibration.seed.toml`, which qrace-runner starts from.
/// The couplers are numbered from 0, in the order of their names. Free it with `qrace_tuner_free_string`.
String? deviceStateToCalibrationSeed(DeviceState? state) {
  final stateAddress = getAddress(state);
  return runNow([state], () => _deviceStateToCalibrationSeed(stateAddress));
}

String? _deviceStateToCalibrationSeed(int stateAddress) {
  final arena = Arena();
  try {
    final stateNative = Pointer<Void>.fromAddress(stateAddress);
    final tomlNative = arena<Pointer<Char>>();
    check(native.deviceStateToCalibrationSeed(stateNative, tomlNative));
    return takeText(tomlNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes a device state to `*json`, as a run's `results.json`. Free it with `qrace_tuner_free_string`.
String? deviceStateToJson(DeviceState? state) {
  final stateAddress = getAddress(state);
  return runNow([state], () => _deviceStateToJson(stateAddress));
}

String? _deviceStateToJson(int stateAddress) {
  final arena = Arena();
  try {
    final stateNative = Pointer<Void>.fromAddress(stateAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.deviceStateToJson(stateNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*fit` the value at `index`, from 0, in the order of their names.
Fit fitsGet(Fits? fits, int index_) {
  final fitsAddress = getAddress(fits);
  return runNow([fits], () => _fitsGet(fitsAddress, index_));
}

Fit _fitsGet(int fitsAddress, int index_) {
  final arena = Arena();
  try {
    final fitsNative = Pointer<Void>.fromAddress(fitsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final fitNative = arena<native.Fit>();
    check(native.fitsGet(fitsNative, indexNative, fitNative));
    return Fit.read(fitNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many values the fits hold.
int fitsGetCount(Fits? fits) {
  final fitsAddress = getAddress(fits);
  return runNow([fits], () => _fitsGetCount(fitsAddress));
}

int _fitsGetCount(int fitsAddress) {
  final arena = Arena();
  try {
    final fitsNative = Pointer<Void>.fromAddress(fitsAddress);
    final countNative = arena<Size>();
    check(native.fitsGetCount(fitsNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// The device file of the device as calibrated: OpenPulse that a program includes as `device.inc` to
/// run the calibrated gates through qrace-control. The text is the caller's, to free with
/// `qrace_tuner_free_string`.
Future<String?> getDeviceFile(Session? session) async {
  final sessionAddress = getAddress(session);
  return await runApart([session], () => _getDeviceFile(sessionAddress));
}

String? _getDeviceFile(int sessionAddress) {
  final arena = Arena();
  try {
    final sessionNative = Pointer<Void>.fromAddress(sessionAddress);
    final openpulseNative = arena<Pointer<Char>>();
    check(native.getDeviceFile(sessionNative, openpulseNative));
    return takeText(openpulseNative.value);
  } finally {
    arena.freeAll();
  }
}

/// The device state: each element's values, and its status per node, which a later session may start from.
/// It is the caller's, to free with `qrace_tuner_device_state_free`.
Future<DeviceState> getDeviceState(Session? session) async {
  final sessionAddress = getAddress(session);
  return DeviceState(await runApart([session], () => _getDeviceState(sessionAddress)));
}

int _getDeviceState(int sessionAddress) {
  final arena = Arena();
  try {
    final sessionNative = Pointer<Void>.fromAddress(sessionAddress);
    final stateNative = arena<Pointer<Void>>();
    check(native.getDeviceState(sessionNative, stateNative));
    return stateNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Reads a hardware configuration from JSON or YAML text, and checks it as qrace-control's
/// `qrace_control_hardware_config_read` does. Free it with `qrace_tuner_hardware_config_free`.
HardwareConfig hardwareConfigRead(String? text, QraceControlFormat format) {
  return HardwareConfig(runNow([], () => _hardwareConfigRead(text, format)));
}

int _hardwareConfigRead(String? text, QraceControlFormat format) {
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

/// Writes a hardware configuration to `*json`. Free it with `qrace_tuner_free_string`.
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

/// Reads limits from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
/// configuration. Free them with `qrace_tuner_limits_free`.
Limits limitsRead(String? text, QraceControlFormat format) {
  return Limits(runNow([], () => _limitsRead(text, format)));
}

int _limitsRead(String? text, QraceControlFormat format) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final formatNative = format.value;
    final limitsNative = arena<Pointer<Void>>();
    check(native.limitsRead(textNative, formatNative, limitsNative));
    return limitsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes limits to `*json`. Free it with `qrace_tuner_free_string`.
String? limitsToJson(Limits? limits) {
  final limitsAddress = getAddress(limits);
  return runNow([limits], () => _limitsToJson(limitsAddress));
}

String? _limitsToJson(int limitsAddress) {
  final arena = Arena();
  try {
    final limitsNative = Pointer<Void>.fromAddress(limitsAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.limitsToJson(limitsNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Reads a node configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
/// configuration. Free it with `qrace_tuner_node_config_free`.
NodeConfig nodeConfigRead(String? text, QraceControlFormat format) {
  return NodeConfig(runNow([], () => _nodeConfigRead(text, format)));
}

int _nodeConfigRead(String? text, QraceControlFormat format) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final formatNative = format.value;
    final configNative = arena<Pointer<Void>>();
    check(native.nodeConfigRead(textNative, formatNative, configNative));
    return configNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes a node configuration to `*json`. Free it with `qrace_tuner_free_string`.
String? nodeConfigToJson(NodeConfig? config) {
  final configAddress = getAddress(config);
  return runNow([config], () => _nodeConfigToJson(configAddress));
}

String? _nodeConfigToJson(int configAddress) {
  final arena = Arena();
  try {
    final configNative = Pointer<Void>.fromAddress(configAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.nodeConfigToJson(configNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Opens a session, connecting to each cluster, and to the SPI rack with couplers. The configuration is copied.
/// The session is the caller's, to close with `qrace_tuner_close`.
Future<Session> open(SessionConfig? config) async {
  final configAddress = getAddress(config);
  return Session(await runApart([config], () => _open(configAddress)));
}

int _open(int configAddress) {
  final arena = Arena();
  try {
    final configNative = Pointer<Void>.fromAddress(configAddress);
    final sessionNative = arena<Pointer<Void>>();
    check(native.open(configNative, sessionNative));
    return sessionNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*outcome` the element at `index`, from 0, in the order of their names, and what the node found
/// of it.
Outcome runGet(Run? run, int index_) {
  final runAddress = getAddress(run);
  return runNow([run], () => _runGet(runAddress, index_));
}

Outcome _runGet(int runAddress, int index_) {
  final arena = Arena();
  try {
    final runNative = Pointer<Void>.fromAddress(runAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final outcomeNative = arena<native.Outcome>();
    check(native.runGet(runNative, indexNative, outcomeNative));
    return Outcome.read(outcomeNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many elements the node ran for.
int runGetCount(Run? run) {
  final runAddress = getAddress(run);
  return runNow([run], () => _runGetCount(runAddress));
}

int _runGetCount(int runAddress) {
  final arena = Arena();
  try {
    final runNative = Pointer<Void>.fromAddress(runAddress);
    final countNative = arena<Size>();
    check(native.runGetCount(runNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// What the node measured. The dataset is the caller's, to free with `qrace_tuner_dataset_free`, and may outlive the
/// run.
Dataset runGetDataset(Run? run) {
  final runAddress = getAddress(run);
  return Dataset(runNow([run], () => _runGetDataset(runAddress)));
}

int _runGetDataset(int runAddress) {
  final arena = Arena();
  try {
    final runNative = Pointer<Void>.fromAddress(runAddress);
    final datasetNative = arena<Pointer<Void>>();
    check(native.runGetDataset(runNative, datasetNative));
    return datasetNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// What the node found of the element at `index`, from 0. That of an element that is not calibrated is
/// `QRACE_TUNER_INVALID_INPUT`. The fits are the caller's, to free with `qrace_tuner_fits_free`, and may outlive the run.
Fits runGetFits(Run? run, int index_) {
  final runAddress = getAddress(run);
  return Fits(runNow([run], () => _runGetFits(runAddress, index_)));
}

int _runGetFits(int runAddress, int index_) {
  final arena = Arena();
  try {
    final runNative = Pointer<Void>.fromAddress(runAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final fitsNative = arena<Pointer<Void>>();
    check(native.runGetFits(runNative, indexNative, fitsNative));
    return fitsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*node` the name of the node that ran. It is valid until the run is freed.
String? runGetNode(Run? run) {
  final runAddress = getAddress(run);
  return runNow([run], () => _runGetNode(runAddress));
}

String? _runGetNode(int runAddress) {
  final arena = Arena();
  try {
    final runNative = Pointer<Void>.fromAddress(runAddress);
    final nodeNative = arena<Pointer<Char>>();
    check(native.runGetNode(runNative, nodeNative));
    return readText(nodeNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Runs one node for every qubit, or every coupler, calibrated or not, and gives its run: each element's
/// fits or failure, and its dataset. The run is the caller's, to free with `qrace_tuner_run_free`.
Future<Run> runNode(Session? session, String? node) async {
  final sessionAddress = getAddress(session);
  return Run(await runApart([session], () => _runNode(sessionAddress, node)));
}

int _runNode(int sessionAddress, String? node) {
  final arena = Arena();
  try {
    final sessionNative = Pointer<Void>.fromAddress(sessionAddress);
    final nodeNative = arena.copyText(node);
    final runNative = arena<Pointer<Void>>();
    check(native.runNode(sessionNative, nodeNative, runNative));
    return runNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Says at which address a cluster of the hardware configuration is, `HOST` or `HOST:PORT`.
void sessionConfigAddCluster(SessionConfig? config, String? name, String? address) {
  final configAddress = getAddress(config);
  return runNow([config], () => _sessionConfigAddCluster(configAddress, name, address));
}

void _sessionConfigAddCluster(int configAddress, String? name, String? address) {
  final arena = Arena();
  try {
    final configNative = Pointer<Void>.fromAddress(configAddress);
    final nameNative = arena.copyText(name);
    final addressNative = arena.copyText(address);
    check(native.sessionConfigAddCluster(configNative, nameNative, addressNative));
  } finally {
    arena.freeAll();
  }
}

/// Sets the nodes that `node` runs after, in place of those it runs after in the graph.
void sessionConfigAddDependency(SessionConfig? config, String? node, List<String?> nodes) {
  final configAddress = getAddress(config);
  return runNow([config], () => _sessionConfigAddDependency(configAddress, node, nodes));
}

void _sessionConfigAddDependency(int configAddress, String? node, List<String?> nodes) {
  final arena = Arena();
  try {
    final configNative = Pointer<Void>.fromAddress(configAddress);
    final nodeNative = arena.copyText(node);
    final nodesNative = arena.copyTexts(nodes);
    final nodeCountNative = getLength('node_count', [nodes.length]);
    check(native.sessionConfigAddDependency(configNative, nodeNative, nodesNative, nodeCountNative));
  } finally {
    arena.freeAll();
  }
}

/// Makes the configuration of a session for these qubits, numbered from 0 in this order in the device file.
/// The address of each cluster of the hardware configuration is still to be added. The documents are copied:
/// they may be freed once it returns. Free it with `qrace_tuner_session_config_free`.
SessionConfig sessionConfigNew(
  List<String?> qubits,
  DeviceConfig? deviceConfig,
  HardwareConfig? hardwareConfig,
) {
  final deviceConfigAddress = getAddress(deviceConfig);
  final hardwareConfigAddress = getAddress(hardwareConfig);
  return SessionConfig(runNow([deviceConfig, hardwareConfig], () => _sessionConfigNew(qubits, deviceConfigAddress, hardwareConfigAddress)));
}

int _sessionConfigNew(List<String?> qubits, int deviceConfigAddress, int hardwareConfigAddress) {
  final arena = Arena();
  try {
    final qubitsNative = arena.copyTexts(qubits);
    final qubitCountNative = getLength('qubit_count', [qubits.length]);
    final deviceConfigNative = Pointer<Void>.fromAddress(deviceConfigAddress);
    final hardwareConfigNative = Pointer<Void>.fromAddress(hardwareConfigAddress);
    final configNative = arena<Pointer<Void>>();
    check(native.sessionConfigNew(qubitsNative, qubitCountNative, deviceConfigNative, hardwareConfigNative, configNative));
    return configNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Sets the couplers to tune, each of two of the qubits. They need `qrace_tuner_session_config_set_spi`.
void sessionConfigSetCouplers(SessionConfig? config, List<String?> couplers) {
  final configAddress = getAddress(config);
  return runNow([config], () => _sessionConfigSetCouplers(configAddress, couplers));
}

void _sessionConfigSetCouplers(int configAddress, List<String?> couplers) {
  final arena = Arena();
  try {
    final configNative = Pointer<Void>.fromAddress(configAddress);
    final couplersNative = arena.copyTexts(couplers);
    final couplerCountNative = getLength('coupler_count', [couplers.length]);
    check(native.sessionConfigSetCouplers(configNative, couplersNative, couplerCountNative));
  } finally {
    arena.freeAll();
  }
}

/// Sets how far the session may go: what is beyond a limit fails its node before it is played or set.
void sessionConfigSetLimits(SessionConfig? config, Limits? limits) {
  final configAddress = getAddress(config);
  final limitsAddress = getAddress(limits);
  return runNow([config, limits], () => _sessionConfigSetLimits(configAddress, limitsAddress));
}

void _sessionConfigSetLimits(int configAddress, int limitsAddress) {
  final configNative = Pointer<Void>.fromAddress(configAddress);
  final limitsNative = Pointer<Void>.fromAddress(limitsAddress);
  check(native.sessionConfigSetLimits(configNative, limitsNative));
}

/// Sets how each node is run, in place of the defaults.
void sessionConfigSetNodeConfig(SessionConfig? config, NodeConfig? nodeConfig) {
  final configAddress = getAddress(config);
  final nodeConfigAddress = getAddress(nodeConfig);
  return runNow([config, nodeConfig], () => _sessionConfigSetNodeConfig(configAddress, nodeConfigAddress));
}

void _sessionConfigSetNodeConfig(int configAddress, int nodeConfigAddress) {
  final configNative = Pointer<Void>.fromAddress(configAddress);
  final nodeConfigNative = Pointer<Void>.fromAddress(nodeConfigAddress);
  check(native.sessionConfigSetNodeConfig(configNative, nodeConfigNative));
}

/// Sets the folder that what the session measures and finds is written to. Nothing is written without one.
void sessionConfigSetOutput(SessionConfig? config, String? output) {
  final configAddress = getAddress(config);
  return runNow([config], () => _sessionConfigSetOutput(configAddress, output));
}

void _sessionConfigSetOutput(int configAddress, String? output) {
  final arena = Arena();
  try {
    final configNative = Pointer<Void>.fromAddress(configAddress);
    final outputNative = arena.copyText(output);
    check(native.sessionConfigSetOutput(configNative, outputNative));
  } finally {
    arena.freeAll();
  }
}

/// Sets where the couplers' currents come from: which DAC biases each, and the port of the SPI rack, a serial
/// port or `socket://HOST:PORT`.
void sessionConfigSetSpi(SessionConfig? config, SpiConfig? spiConfig, String? spiPort) {
  final configAddress = getAddress(config);
  final spiConfigAddress = getAddress(spiConfig);
  return runNow([config, spiConfig], () => _sessionConfigSetSpi(configAddress, spiConfigAddress, spiPort));
}

void _sessionConfigSetSpi(int configAddress, int spiConfigAddress, String? spiPort) {
  final arena = Arena();
  try {
    final configNative = Pointer<Void>.fromAddress(configAddress);
    final spiConfigNative = Pointer<Void>.fromAddress(spiConfigAddress);
    final spiPortNative = arena.copyText(spiPort);
    check(native.sessionConfigSetSpi(configNative, spiConfigNative, spiPortNative));
  } finally {
    arena.freeAll();
  }
}

/// Sets what an earlier session found, laid over the device configuration.
void sessionConfigSetStart(SessionConfig? config, DeviceState? start) {
  final configAddress = getAddress(config);
  final startAddress = getAddress(start);
  return runNow([config, start], () => _sessionConfigSetStart(configAddress, startAddress));
}

void _sessionConfigSetStart(int configAddress, int startAddress) {
  final configNative = Pointer<Void>.fromAddress(configAddress);
  final startNative = Pointer<Void>.fromAddress(startAddress);
  check(native.sessionConfigSetStart(configNative, startNative));
}

/// Sets how long a cluster may take to answer, and to run a program beyond how long it plays: 60,000 ms if
/// this is not called.
void sessionConfigSetTimeout(SessionConfig? config, int timeoutMs) {
  final configAddress = getAddress(config);
  return runNow([config], () => _sessionConfigSetTimeout(configAddress, timeoutMs));
}

void _sessionConfigSetTimeout(int configAddress, int timeoutMs) {
  final configNative = Pointer<Void>.fromAddress(configAddress);
  final timeoutMsNative = timeoutMs;
  check(native.sessionConfigSetTimeout(configNative, timeoutMsNative));
}

/// Reads an SPI configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
/// configuration: each DAC's module, number, ramp and limit, in their ranges. Free it with
/// `qrace_tuner_spi_config_free`.
SpiConfig spiConfigRead(String? text, QraceControlFormat format) {
  return SpiConfig(runNow([], () => _spiConfigRead(text, format)));
}

int _spiConfigRead(String? text, QraceControlFormat format) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final formatNative = format.value;
    final configNative = arena<Pointer<Void>>();
    check(native.spiConfigRead(textNative, formatNative, configNative));
    return configNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes an SPI configuration to `*json`, each DAC with its ramp and limit. Free it with
/// `qrace_tuner_free_string`.
String? spiConfigToJson(SpiConfig? config) {
  final configAddress = getAddress(config);
  return runNow([config], () => _spiConfigToJson(configAddress));
}

String? _spiConfigToJson(int configAddress) {
  final arena = Arena();
  try {
    final configNative = Pointer<Void>.fromAddress(configAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.spiConfigToJson(configNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Starts running these nodes, in the order given, each for every qubit or coupler, calibrated or not, whatever they
/// depend on; one that fails a node is not run for the nodes after it. The tune is as `qrace_tuner_start_tune`'s.
Future<Tune> startNodes(Session? session, List<String?> nodes) async {
  final sessionAddress = getAddress(session);
  return Tune(await runApart([session], () => _startNodes(sessionAddress, nodes)));
}

int _startNodes(int sessionAddress, List<String?> nodes) {
  final arena = Arena();
  try {
    final sessionNative = Pointer<Void>.fromAddress(sessionAddress);
    final nodesNative = arena.copyTexts(nodes);
    final nodeCountNative = getLength('node_count', [nodes.length]);
    final tuneNative = arena<Pointer<Void>>();
    check(native.startNodes(sessionNative, nodesNative, nodeCountNative, tuneNative));
    return tuneNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Starts running `target` and the nodes it depends on, for each element not yet calibrated for them. Go through it
/// with `qrace_tuner_tune_advance`: a node runs only as it is called again after the node's start. Until the tune is at
/// its end or is freed, the session refuses other calls but `qrace_tuner_stop`. The tune is the
/// caller's, to free with `qrace_tuner_tune_free`.
Future<Tune> startTune(Session? session, String? target) async {
  final sessionAddress = getAddress(session);
  return Tune(await runApart([session], () => _startTune(sessionAddress, target)));
}

int _startTune(int sessionAddress, String? target) {
  final arena = Arena();
  try {
    final sessionNative = Pointer<Void>.fromAddress(sessionAddress);
    final targetNative = arena.copyText(target);
    final tuneNative = arena<Pointer<Void>>();
    check(native.startTune(sessionNative, targetNative, tuneNative));
    return tuneNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Asks the session's tune to stop before its next node, and a coupler node, of a tune or of
/// `qrace_tuner_run_node`, before its next current: the call that runs it then returns `QRACE_TUNER_STOPPED`, and the
/// couplers' currents are put back. It may be called from any thread. While neither runs, it does nothing. Null is
/// ignored.
void stop(Session? session) {
  final sessionAddress = getAddress(session);
  return runNow([session], () => _stop(sessionAddress));
}

void _stop(int sessionAddress) {
  final sessionNative = Pointer<Void>.fromAddress(sessionAddress);
  native.stop(sessionNative);
}

/// Goes on to the next event of a tune, and waits for it: until a node starts, or until it has run. `*has_event` is
/// false once every node has run. What ends a tune early, such as `qrace_tuner_stop` or a lost connection, is the
/// status of the call that would have given the event after it.
Future<bool> tuneAdvance(Tune? tune) async {
  final tuneAddress = getAddress(tune);
  return await runApart([tune], () => _tuneAdvance(tuneAddress));
}

bool _tuneAdvance(int tuneAddress) {
  final arena = Arena();
  try {
    final tuneNative = Pointer<Void>.fromAddress(tuneAddress);
    final hasEventNative = arena<Bool>();
    check(native.tuneAdvance(tuneNative, hasEventNative));
    return hasEventNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Ends a tune before its last event: stops it, as `qrace_tuner_stop` does, and waits until the node in hand has run.
/// The tune is then at no event, and the session takes other calls. A tune at its end is left as it is.
Future<void> tuneEnd(Tune? tune) async {
  final tuneAddress = getAddress(tune);
  return await runApart([tune], () => _tuneEnd(tuneAddress));
}

void _tuneEnd(int tuneAddress) {
  final tuneNative = Pointer<Void>.fromAddress(tuneAddress);
  check(native.tuneEnd(tuneNative));
}

/// Writes to `*event` the event a tune is at. A tune is at none before `qrace_tuner_tune_advance` gives the first and
/// after the last, which is `QRACE_TUNER_INVALID_INPUT`.
Event tuneGetEvent(Tune? tune) {
  final tuneAddress = getAddress(tune);
  return runNow([tune], () => _tuneGetEvent(tuneAddress));
}

Event _tuneGetEvent(int tuneAddress) {
  final arena = Arena();
  try {
    final tuneNative = Pointer<Void>.fromAddress(tuneAddress);
    final eventNative = arena<native.Event>();
    check(native.tuneGetEvent(tuneNative, eventNative));
    return Event.read(eventNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// What the node found and measured whose end a tune is at. At the start of one it is `QRACE_TUNER_INVALID_INPUT`. The
/// run is the caller's, to free with `qrace_tuner_run_free`, and may outlive the tune.
Run tuneGetRun(Tune? tune) {
  final tuneAddress = getAddress(tune);
  return Run(runNow([tune], () => _tuneGetRun(tuneAddress)));
}

int _tuneGetRun(int tuneAddress) {
  final arena = Arena();
  try {
    final tuneNative = Pointer<Void>.fromAddress(tuneAddress);
    final runNative = arena<Pointer<Void>>();
    check(native.tuneGetRun(tuneNative, runNative));
    return runNative.value.address;
  } finally {
    arena.freeAll();
  }
}

