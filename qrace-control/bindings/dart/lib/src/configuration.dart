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

import 'document.dart';
import 'generated/qrace_control/api.dart' as layer;

/// The configuration of a device: its qubits, and how each gate is played on them.
final class DeviceConfig {
  DeviceConfig._(this._handle);

  /// Reads a file whose name ends in `.json`, `.yaml` or `.yml`.
  factory DeviceConfig.fromFile(String path) => DeviceConfig._read(readDocument(path));

  factory DeviceConfig.fromJson(String text) => DeviceConfig._read((text: text, format: layer.Format.json));

  factory DeviceConfig.fromYaml(String text) => DeviceConfig._read((text: text, format: layer.Format.yaml));

  factory DeviceConfig._read(Document document) {
    return DeviceConfig._(layer.deviceConfigRead(document.text, document.format));
  }

  final layer.DeviceConfig _handle;

  /// Gives the configuration as the text of JSON.
  String toJson() => layer.deviceConfigToJson(_handle)!;
}

/// The configuration of the hardware: its clusters, and what each of their ports is wired to.
final class HardwareConfig {
  HardwareConfig._(this._handle);

  /// Reads a file whose name ends in `.json`, `.yaml` or `.yml`.
  factory HardwareConfig.fromFile(String path) => HardwareConfig._read(readDocument(path));

  factory HardwareConfig.fromJson(String text) {
    return HardwareConfig._read((text: text, format: layer.Format.json));
  }

  factory HardwareConfig.fromYaml(String text) {
    return HardwareConfig._read((text: text, format: layer.Format.yaml));
  }

  factory HardwareConfig._read(Document document) {
    return HardwareConfig._(layer.hardwareConfigRead(document.text, document.format));
  }

  final layer.HardwareConfig _handle;

  /// Gives the configuration as the text of JSON.
  String toJson() => layer.hardwareConfigToJson(_handle)!;
}

/// What one cluster does to run a program: its settings, and what each of its sequencers plays.
final class ClusterInstructions {
  ClusterInstructions._(this._handle);

  /// Reads what [toJson] gave, as in another isolate or process than compiled it.
  factory ClusterInstructions.fromJson(String text) {
    return ClusterInstructions._(layer.clusterInstructionsRead(text, layer.Format.json));
  }

  final layer.ClusterInstructions _handle;

  /// Gives the instructions as the text of JSON.
  String toJson() => layer.clusterInstructionsToJson(_handle)!;
}

/// Gives what the library knows the device by.
layer.DeviceConfig getDeviceHandle(DeviceConfig device) => device._handle;

/// Gives what the library knows the hardware by.
layer.HardwareConfig getHardwareHandle(HardwareConfig hardware) => hardware._handle;

/// Gives what the library knows the instructions by.
layer.ClusterInstructions getInstructionsHandle(ClusterInstructions instructions) => instructions._handle;

/// Makes instructions of what the library knows them by.
ClusterInstructions makeInstructions(layer.ClusterInstructions handle) => ClusterInstructions._(handle);
