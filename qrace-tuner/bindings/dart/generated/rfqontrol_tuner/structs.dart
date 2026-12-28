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
//
// Generated from the abi.json of rfqontrol_tuner by rfqontrol-bindgen. Do not edit.

import 'dart:ffi';

import 'enums.dart';
import 'native.dart' as native;
import 'runtime.dart';

/// What a sweep steps through. Its pointers are valid until what holds the dataset is freed.
final class Axis {
  const Axis({
    this.name,
    this.values = const [],
    this.attributes,
  });

  final String? name;
  final List<double> values;
  /// Its attributes, a JSON object.
  final String? attributes;

  static Axis read(native.Axis source) {
    return Axis(
      name: readText(source.name),
      values: readArray(source.values, source.length, (index) => source.values[index]),
      attributes: readText(source.attributes),
    );
  }
}

/// A node of a tune starting, for its elements, or ending. Its pointers are valid until the tune's next event is
/// asked for.
final class Event {
  const Event({
    this.kind = EventKind.started,
    this.node,
    this.elements = const [],
  });

  final EventKind kind;
  final String? node;
  /// The qubits or couplers the node runs for, or ran for.
  final List<String?> elements;

  static Event read(native.Event source) {
    return Event(
      kind: EventKind.read(source.kind),
      node: readText(source.node),
      elements: readArray(source.elements, source.elementCount, (index) => readText(source.elements[index])),
    );
  }
}

/// A value an analysis found, with its standard error if the fit gives one. `name` is valid until what holds
/// it is freed.
final class Fit {
  const Fit({
    this.name,
    this.value = 0,
    this.error = 0,
    this.hasError = false,
  });

  final String? name;
  final double value;
  /// The standard error, if `has_error`.
  final double error;
  final bool hasError;

  static Fit read(native.Fit source) {
    return Fit(
      name: readText(source.name),
      value: source.value,
      error: source.error,
      hasError: source.hasError,
    );
  }
}

/// One element of a run: `RFQ_TUNER_OK` with a null `message`, or the status and the message of why it is not
/// calibrated. Its pointers are valid until the run is freed.
final class Outcome {
  const Outcome({
    this.element,
    this.status = Status.ok,
    this.message,
  });

  final String? element;
  final Status status;
  final String? message;

  static Outcome read(native.Outcome source) {
    return Outcome(
      element: readText(source.element),
      status: Status.read(source.status),
      message: readText(source.message),
    );
  }
}

/// What was measured over the axes it names, in C order, the last axis varying fastest: `length` is the
/// product of their lengths. `imaginary` is null for a real variable. Its pointers are valid until what
/// holds the dataset is freed.
final class Variable {
  const Variable({
    this.name,
    this.axes = const [],
    this.real = const [],
    this.imaginary = const [],
    this.attributes,
  });

  final String? name;
  final List<String?> axes;
  final List<double> real;
  final List<double> imaginary;
  /// Its attributes, a JSON object.
  final String? attributes;

  static Variable read(native.Variable source) {
    return Variable(
      name: readText(source.name),
      axes: readArray(source.axes, source.axisCount, (index) => readText(source.axes[index])),
      real: readArray(source.real, source.length, (index) => source.real[index]),
      imaginary: readArray(source.imaginary, source.length, (index) => source.imaginary[index]),
      attributes: readText(source.attributes),
    );
  }
}

