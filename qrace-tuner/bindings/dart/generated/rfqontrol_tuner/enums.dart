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

/// How the text of a document is written. Defined alike in `rfqontrol.h` and `rfqontrol_twin.h`.
enum RfqFormat {
  json(0),
  yaml(1),
  toml(2);

  const RfqFormat(this.value);

  final int value;

  static RfqFormat read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no RfqFormat: it is of another version'),
    );
  }
}

/// Whether a node of a tune is starting or has ended.
enum EventKind {
  started(0),
  finished(1);

  const EventKind(this.value);

  final int value;

  static EventKind read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no EventKind: it is of another version'),
    );
  }
}

/// What a function did: `RFQ_TUNER_OK`, or why it failed, which `rfq_tuner_last_error_message` says.
enum Status {
  ok(0),
  /// An instrument could not be reached, or the connection broke.
  connectionError(1),
  /// An instrument did not answer in time.
  timeout(2),
  /// An instrument answered with something its protocol does not allow.
  protocolError(3),
  /// An instrument reported an error of its own.
  instrumentError(4),
  /// An instrument, or something asked of it, is not supported.
  unsupported(5),
  /// The caller passed a value that cannot be used.
  invalidInput(6),
  /// A fault in rfqontrol-tuner itself.
  internalError(7),
  /// The caller stopped what was being done before it was done.
  stopped(8),
  /// A file could not be read or written.
  ioError(9),
  /// An analysis could not find what it looks for.
  analysisFailed(10);

  const Status(this.value);

  final int value;

  static Status read(int value) {
    return values.firstWhere(
      (item) => item.value == value,
      orElse: () => throw StateError('the library gave $value, which is no Status: it is of another version'),
    );
  }
}

