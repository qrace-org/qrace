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

import 'generated/qrace_control/api.dart' as layer;

/// Gives the value of an `input` of a program to the library: a `bool`, an `int`, a `double`, or a list of
/// them, which holds a list for each row if it has several dimensions.
void addInput(layer.ConversionOptions options, String name, Object value) {
  final dimensions = _getDimensions(value);
  final values = _flatten(value, dimensions, name);
  if (values.every((value) => value is bool)) {
    layer.conversionOptionsAddBools(options, name, values.cast(), dimensions);
  } else if (values.every((value) => value is int)) {
    layer.conversionOptionsAddIntegers(options, name, values.cast(), dimensions);
  } else if (values.every((value) => value is num)) {
    final numbers = [for (final value in values) (value as num).toDouble()];
    layer.conversionOptionsAddFloats(options, name, numbers, dimensions);
  } else {
    throw ArgumentError.value(value, name, 'an input is of numbers, or of truth values');
  }
}

/// How many values there are in each dimension, by the first of each. One value has none.
List<int> _getDimensions(Object value) {
  final dimensions = <int>[];
  Object? first = value;
  while (first is List) {
    dimensions.add(first.length);
    first = first.isEmpty ? null : first.first;
  }
  return dimensions;
}

/// The values, row by row.
List<Object?> _flatten(Object value, List<int> dimensions, String name) {
  var values = <Object?>[value];
  for (final length in dimensions) {
    if (values.any((row) => row is! List || row.length != length)) {
      throw ArgumentError.value(value, name, 'the rows of an input differ in length');
    }
    values = [for (final row in values) ...row as List];
  }
  return values;
}
