// This code is part of rfqontrol-tuner.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

import 'dart:convert';

import 'generated/rfqontrol_tuner/api.dart' as layer;

/// What a sweep steps through.
final class Axis {
  const Axis({required this.values, required this.attributes});

  final List<double> values;

  /// What more is known of it.
  final Map<String, Object?> attributes;
}

/// What was measured over the axes it names. Its values are in one list, the last axis varying fastest.
final class Variable {
  const Variable({
    required this.axes,
    required this.shape,
    required this.real,
    required this.imaginary,
    required this.attributes,
  });

  final List<String> axes;

  /// The length of each axis.
  final List<int> shape;

  /// The values, or their I if they are points of I and Q.
  final List<double> real;

  /// The Q of each value, or null if they are not points of I and Q.
  final List<double>? imaginary;

  /// What more is known of it.
  final Map<String, Object?> attributes;
}

/// What a node measured, by name.
final class Dataset {
  const Dataset({required this.axes, required this.variables, required this.attributes});

  final Map<String, Axis> axes;
  final Map<String, Variable> variables;

  /// What the node was run with.
  final Map<String, Object?> attributes;
}

/// Reads the dataset that a session with an output recorded in a folder.
Future<Dataset> readDataset(String folder) async => copyDataset(await layer.datasetRead(folder));

/// Copies a dataset out of the library.
Dataset copyDataset(layer.Dataset handle) {
  final axes = _copyAxes(handle);
  return Dataset(
    axes: axes,
    variables: _copyVariables(handle, axes),
    attributes: _readAttributes(layer.datasetGetAttributes(handle)),
  );
}

Map<String, Axis> _copyAxes(layer.Dataset handle) {
  final axes = <String, Axis>{};
  for (var index = 0; index < layer.datasetGetAxisCount(handle); index++) {
    final axis = layer.datasetGetAxis(handle, index);
    axes[axis.name!] = Axis(values: axis.values, attributes: _readAttributes(axis.attributes));
  }
  return axes;
}

Map<String, Variable> _copyVariables(layer.Dataset handle, Map<String, Axis> axes) {
  final variables = <String, Variable>{};
  for (var index = 0; index < layer.datasetGetVariableCount(handle); index++) {
    final variable = layer.datasetGetVariable(handle, index);
    final names = [for (final axis in variable.axes) axis!];
    variables[variable.name!] = Variable(
      axes: names,
      shape: [for (final name in names) axes[name]!.values.length],
      real: variable.real,
      imaginary: variable.imaginary.isEmpty ? null : variable.imaginary,
      attributes: _readAttributes(variable.attributes),
    );
  }
  return variables;
}

Map<String, Object?> _readAttributes(String? text) => jsonDecode(text!) as Map<String, Object?>;
