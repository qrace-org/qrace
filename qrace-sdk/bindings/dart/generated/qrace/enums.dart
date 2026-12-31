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
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

/// Which qubits a layer of an ansatz ties together, each pair with a `cx`.
enum Entanglement {
  /// Each qubit with the next, the last pair first. It gives the same as
  /// `QRACE_ENTANGLEMENT_FULL`, with fewer gates.
  reverseLinear(0),
  /// Each qubit with the next, the first pair first.
  linear(1),
  /// The last qubit with the first, and then as `QRACE_ENTANGLEMENT_LINEAR`.
  circular(2),
  /// Each qubit with every one after it.
  full(3);

  const Entanglement(this.value);

  final int value;

  static Entanglement read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no Entanglement: it is of another version'),
    );
  }
}

/// How far a job is.
enum JobStatus {
  /// It waits for its turn.
  queued(0),
  running(1),
  /// It ran, and what it measured can be read.
  done(2),
  cancelled(3),
  failed(4);

  const JobStatus(this.value);

  final int value;

  static JobStatus read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no JobStatus: it is of another version'),
    );
  }
}

/// How far a backend works out what it measures, as Qiskit names and numbers it.
enum MeasLevel {
  /// The signal itself, a complex number for each nanosecond of the readout.
  raw(0),
  /// The signal of a readout as one point in the IQ plane.
  kerneled(1),
  /// Whether each point is a 0 or a 1.
  classified(2);

  const MeasLevel(this.value);

  final int value;

  static MeasLevel read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no MeasLevel: it is of another version'),
    );
  }
}

/// Whether a backend sends each shot or their mean.
enum MeasReturnType {
  /// Each shot.
  single(0),
  /// The mean of the shots.
  average(1);

  const MeasReturnType(this.value);

  final int value;

  static MeasReturnType read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no MeasReturnType: it is of another version'),
    );
  }
}

/// Where a request is.
enum RequestStatus {
  /// Nobody has decided on it yet.
  pending(0),
  granted(1),
  declined(2),
  /// The one who asked took it back.
  withdrawn(3);

  const RequestStatus(this.value);

  final int value;

  static RequestStatus read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no RequestStatus: it is of another version'),
    );
  }
}

/// What a call came to. Anything but `QRACE_OK` is a failure.
///
/// The numbers are those of qrace-control's `QraceControlStatus`, which has more of them: qrace has no
/// instrument to fail.
enum Status {
  ok(0),
  /// A server could not be reached, or the connection broke.
  connectionError(1),
  /// A server did not answer in time.
  timeout(2),
  /// A server or a quantum computer reported a failure of its own, such as a job that failed.
  backendError(4),
  /// What is asked is not supported: a statement that is not simulated yet, or a circuit of
  /// more qubits than fit in memory.
  unsupported(5),
  /// The caller passed a value that cannot be used.
  invalidInput(6),
  /// A fault in qrace itself.
  internalError(7);

  const Status(this.value);

  final int value;

  static Status read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no Status: it is of another version'),
    );
  }
}

/// The page a drawing is made for.
enum Theme {
  /// Dark lines on white.
  light(0),
  /// Light lines on near black.
  dark(1);

  const Theme(this.value);

  final int value;

  static Theme read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no Theme: it is of another version'),
    );
  }
}

