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

import 'generated/rfqontrol_tuner/enums.dart' as layer;

/// What went wrong, as a program may want to tell it apart.
enum ErrorKind {
  /// An instrument could not be reached, or the connection broke.
  connection,

  /// An instrument did not answer in time.
  timeout,

  /// An instrument answered with something its protocol does not allow.
  protocol,

  /// An instrument reported an error of its own.
  instrument,

  /// An instrument, or something asked of it, is not supported.
  unsupported,

  /// A value cannot be used.
  invalidInput,

  /// It was stopped before it was done.
  stopped,

  /// A file could not be read or written.
  io,

  /// An analysis did not find what it looks for.
  analysisFailed,

  /// A fault of rfqontrol-tuner's own.
  internal,
}

/// The library refused what it was asked, an instrument failed, or a node did not calibrate an element.
final class TunerException implements Exception {
  const TunerException(this.kind, this.message);

  final ErrorKind kind;

  /// What went wrong, in words.
  final String message;

  @override
  String toString() => 'TunerException: $message';
}

/// Makes what the generated layer throws.
TunerException makeLibraryError(layer.Status status, String message, int line, int column, String? detail) {
  return makeException(status, message);
}

/// Makes the exception of what the library says of a call that failed, or of an element.
TunerException makeException(layer.Status status, String message) {
  final kind = switch (status) {
    layer.Status.connectionError => ErrorKind.connection,
    layer.Status.timeout => ErrorKind.timeout,
    layer.Status.protocolError => ErrorKind.protocol,
    layer.Status.instrumentError => ErrorKind.instrument,
    layer.Status.unsupported => ErrorKind.unsupported,
    layer.Status.invalidInput => ErrorKind.invalidInput,
    layer.Status.stopped => ErrorKind.stopped,
    layer.Status.ioError => ErrorKind.io,
    layer.Status.analysisFailed => ErrorKind.analysisFailed,
    layer.Status.internalError || layer.Status.ok => ErrorKind.internal,
  };
  return TunerException(kind, message);
}
