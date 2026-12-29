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
// Generated from the abi.json of qrace_twin by qrace-control-bindgen. Do not edit.

/// How the text of a chip or a wiring is written. Defined alike in `qrace_control.h`.
enum QraceControlFormat {
  json(0),
  yaml(1),
  toml(2);

  const QraceControlFormat(this.value);

  final int value;

  static QraceControlFormat read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no QraceControlFormat: it is of another version'),
    );
  }
}

/// The type of a module of a twin's cluster.
enum ModuleType {
  qcm(0),
  qcmRf(1),
  qrm(2),
  qrmRf(3),
  qtm(4);

  const ModuleType(this.value);

  final int value;

  static ModuleType read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no ModuleType: it is of another version'),
    );
  }
}

/// Where a drive's carrier goes by a positive phase shift.
enum PhaseDirection {
  /// Behind, as the `Rz` of `qblox-scheduler` needs. It is the default.
  behind(0),
  /// Ahead, as Qblox documents.
  ahead(1);

  const PhaseDirection(this.value);

  final int value;

  static PhaseDirection read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no PhaseDirection: it is of another version'),
    );
  }
}

/// What a call came to. Anything but `QRACE_TWIN_OK` is a failure.
enum Status {
  ok(0),
  /// The caller passed a value that cannot be used: a chip, a wiring or an option the twin
  /// refuses, or a null pointer.
  invalidInput(1),
  /// An instrument of the twin could not listen on a port.
  listenError(2),
  /// A fault in the twin itself.
  internalError(3);

  const Status(this.value);

  final int value;

  static Status read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no Status: it is of another version'),
    );
  }
}

