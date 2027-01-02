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

import 'dart:io';

import 'generated/qrace_tuner/api.dart' as layer;
import 'generated/qrace_tuner/runtime.dart' show NativeHandle;

/// What is read from the text of a document, and checked. The classes below are each one kind.
sealed class Document<Handle extends NativeHandle> {
  Document._(this._handle);

  final Handle _handle;

  /// Gives what was read as the text of JSON.
  String toJson();
}

/// What is known of the chip before it is tuned: tergite-tuner's `device_config.toml`.
final class DeviceConfig extends Document<layer.DeviceConfig> {
  DeviceConfig._(super.handle) : super._();

  /// Reads a file whose name ends in `.json` or `.toml`.
  factory DeviceConfig.fromFile(String path) => DeviceConfig._read(_getFormat(path), _readText(path));

  factory DeviceConfig.fromJson(String text) => DeviceConfig._read(layer.QraceControlFormat.json, text);

  factory DeviceConfig.fromToml(String text) => DeviceConfig._read(layer.QraceControlFormat.toml, text);

  factory DeviceConfig._read(layer.QraceControlFormat format, String text) {
    return DeviceConfig._(layer.deviceConfigRead(text, format));
  }

  @override
  String toJson() => layer.deviceConfigToJson(_handle)!;
}

/// How each node is run where its defaults do not do: tergite-tuner's `node_config.toml`.
final class NodeConfig extends Document<layer.NodeConfig> {
  NodeConfig._(super.handle) : super._();

  /// Reads a file whose name ends in `.json` or `.toml`.
  factory NodeConfig.fromFile(String path) => NodeConfig._read(_getFormat(path), _readText(path));

  factory NodeConfig.fromJson(String text) => NodeConfig._read(layer.QraceControlFormat.json, text);

  factory NodeConfig.fromToml(String text) => NodeConfig._read(layer.QraceControlFormat.toml, text);

  factory NodeConfig._read(layer.QraceControlFormat format, String text) {
    return NodeConfig._(layer.nodeConfigRead(text, format));
  }

  @override
  String toJson() => layer.nodeConfigToJson(_handle)!;
}

/// The modules of each cluster, and what they are wired to: a hardware configuration of qblox-scheduler.
final class HardwareConfig extends Document<layer.HardwareConfig> {
  HardwareConfig._(super.handle) : super._();

  /// Reads a file whose name ends in `.json`, `.yaml` or `.yml`.
  factory HardwareConfig.fromFile(String path) => HardwareConfig._read(_getFormat(path), _readText(path));

  factory HardwareConfig.fromJson(String text) => HardwareConfig._read(layer.QraceControlFormat.json, text);

  factory HardwareConfig.fromYaml(String text) => HardwareConfig._read(layer.QraceControlFormat.yaml, text);

  factory HardwareConfig._read(layer.QraceControlFormat format, String text) {
    return HardwareConfig._(layer.hardwareConfigRead(text, format));
  }

  @override
  String toJson() => layer.hardwareConfigToJson(_handle)!;
}

/// The DAC that biases each coupler, its ramp and its limit: tergite-tuner's `spi_config.toml`.
final class SpiConfig extends Document<layer.SpiConfig> {
  SpiConfig._(super.handle) : super._();

  /// Reads a file whose name ends in `.json` or `.toml`.
  factory SpiConfig.fromFile(String path) => SpiConfig._read(_getFormat(path), _readText(path));

  factory SpiConfig.fromJson(String text) => SpiConfig._read(layer.QraceControlFormat.json, text);

  factory SpiConfig.fromToml(String text) => SpiConfig._read(layer.QraceControlFormat.toml, text);

  factory SpiConfig._read(layer.QraceControlFormat format, String text) {
    return SpiConfig._(layer.spiConfigRead(text, format));
  }

  @override
  String toJson() => layer.spiConfigToJson(_handle)!;
}

/// How far a session may go. What is beyond a limit fails its node before it is played or set.
final class Limits extends Document<layer.Limits> {
  Limits._(super.handle) : super._();

  /// Reads a file whose name ends in `.json` or `.toml`.
  factory Limits.fromFile(String path) => Limits._read(_getFormat(path), _readText(path));

  factory Limits.fromJson(String text) => Limits._read(layer.QraceControlFormat.json, text);

  factory Limits.fromToml(String text) => Limits._read(layer.QraceControlFormat.toml, text);

  factory Limits._read(layer.QraceControlFormat format, String text) {
    return Limits._(layer.limitsRead(text, format));
  }

  @override
  String toJson() => layer.limitsToJson(_handle)!;
}

/// What the nodes found of each qubit and coupler, and which of them it is calibrated for: tergite-tuner's
/// `results.json`.
final class DeviceState extends Document<layer.DeviceState> {
  DeviceState._(super.handle) : super._();

  /// Reads a file whose name ends in `.json` or `.toml`.
  factory DeviceState.fromFile(String path) => DeviceState._read(_getFormat(path), _readText(path));

  factory DeviceState.fromJson(String text) => DeviceState._read(layer.QraceControlFormat.json, text);

  factory DeviceState.fromToml(String text) => DeviceState._read(layer.QraceControlFormat.toml, text);

  factory DeviceState._read(layer.QraceControlFormat format, String text) {
    return DeviceState._(layer.deviceStateRead(text, format));
  }

  @override
  String toJson() => layer.deviceStateToJson(_handle)!;

  /// Gives it as the text of a calibration seed file, `calibration.seed.toml`, which qrace-runner starts from.
  String toCalibrationSeed() => layer.deviceStateToCalibrationSeed(_handle)!;
}

/// Gives what the library knows a document by.
Handle getHandle<Handle extends NativeHandle>(Document<Handle> document) => document._handle;

/// Makes a device state of what the library knows it by.
DeviceState makeDeviceState(layer.DeviceState handle) => DeviceState._(handle);

/// Gives the format that the end of a file's name says it is in.
layer.QraceControlFormat _getFormat(String path) {
  return switch (path.split('.').last.toLowerCase()) {
    'json' => layer.QraceControlFormat.json,
    'toml' => layer.QraceControlFormat.toml,
    'yaml' || 'yml' => layer.QraceControlFormat.yaml,
    _ => throw ArgumentError.value(path, 'path', 'must end in .json, .toml, .yaml or .yml'),
  };
}

/// Reads a text, without the byte order mark that some editors start a file with.
String _readText(String path) {
  final text = File(path).readAsStringSync();
  return text.startsWith('\uFEFF') ? text.substring(1) : text;
}
