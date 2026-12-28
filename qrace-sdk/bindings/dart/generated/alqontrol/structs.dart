// This code is part of alqontrol.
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
// Generated from the abi.json of alqontrol by rfqontrol-bindgen. Do not edit.

import 'dart:ffi';

import 'native.dart' as native;
import 'runtime.dart';

/// What a server says of a quantum computer.
final class BackendInfo {
  const BackendInfo({
    this.name,
    this.version_,
    this.description,
    this.numQubits = 0,
    this.isOnline = false,
    this.isSimulator = false,
  });

  /// Zero-terminated text the backend owns, valid until it is freed, as are the two below.
  final String? name;
  final String? version_;
  /// What its owners say of it, or empty text.
  final String? description;
  final int numQubits;
  final bool isOnline;
  final bool isSimulator;

  static BackendInfo read(native.BackendInfo source) {
    return BackendInfo(
      name: readText(source.name),
      version_: readText(source.version_),
      description: readText(source.description),
      numQubits: source.numQubits,
      isOnline: source.isOnline,
      isSimulator: source.isSimulator,
    );
  }
}

/// A complex number: a real and an imaginary part.
final class Complex {
  const Complex({
    this.re = 0,
    this.im = 0,
  });

  final double re;
  final double im;

  void copyTo(native.Complex target, Arena arena) {
    target.re = this.re;
    target.im = this.im;
  }

  static Pointer<native.Complex> copyAll(List<Complex> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Complex>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static Complex read(native.Complex source) {
    return Complex(
      re: source.re,
      im: source.im,
    );
  }
}

/// One key and its count: a value of the bits and how many shots measured it, or the name of
/// an operation and how many of it a circuit has.
final class Count {
  const Count({
    this.key,
    this.count = 0,
  });

  /// A value of the bits is written as Qiskit writes it: a character a bit, the first bit of
  /// a register last, and the registers apart by a space, the first register last.
  /// Zero-terminated text the counts own, valid until the counts are freed.
  final String? key;
  final int count;

  static Count read(native.Count source) {
    return Count(
      key: readText(source.key),
      count: source.count,
    );
  }
}

/// Two qubits of a device that a gate can be on, whichever is the first.
final class Coupling {
  const Coupling({
    this.qubit1 = 0,
    this.qubit2 = 0,
  });

  final int qubit1;
  final int qubit2;

  void copyTo(native.Coupling target, Arena arena) {
    target.qubit1 = checkRange(this.qubit1, 0, maxSize, 'qubit1');
    target.qubit2 = checkRange(this.qubit2, 0, maxSize, 'qubit2');
  }

  static Pointer<native.Coupling> copyAll(List<Coupling> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Coupling>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static Coupling read(native.Coupling source) {
    return Coupling(
      qubit1: source.qubit1,
      qubit2: source.qubit2,
    );
  }
}

/// One Pauli string of an observable, and the number it is multiplied by.
final class PauliTerm {
  const PauliTerm({
    this.label,
    this.coefficient = 0,
  });

  /// Zero-terminated text the observable owns, valid until the observable is freed.
  final String? label;
  final double coefficient;

  static PauliTerm read(native.PauliTerm source) {
    return PauliTerm(
      label: readText(source.label),
      coefficient: source.coefficient,
    );
  }
}

/// Qubits or bits declared under one name.
final class Register {
  const Register({
    this.name,
    this.size = 0,
    this.isIndexed = false,
  });

  /// Zero-terminated text the circuit owns, valid until the circuit is freed.
  final String? name;
  final int size;
  /// Whether it is declared with a size, as `qubit[2] q;`, so that its members are `q[0]` and
  /// `q[1]`. One declared without, as `qubit q;`, is `q`.
  final bool isIndexed;

  static Register read(native.Register source) {
    return Register(
      name: readText(source.name),
      size: source.size,
      isIndexed: source.isIndexed,
    );
  }
}

