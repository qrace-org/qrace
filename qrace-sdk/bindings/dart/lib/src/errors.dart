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

import 'generated/alqontrol/enums.dart' as layer;

/// What went wrong, as a program may want to tell it apart.
enum ErrorKind {
  /// A value cannot be used, or a program has a mistake in it.
  invalidInput,

  /// What is asked is not supported.
  unsupported,

  /// A fault of alqontrol's own.
  internal,

  /// A server could not be reached, or the connection broke.
  connectionError,

  /// A server did not answer in time.
  timeout,

  /// A server or a quantum computer reported a failure of its own, such as a job that failed.
  backendError,
}

/// The library refused what it was asked.
final class AlqontrolException implements Exception {
  const AlqontrolException(this.kind, this.message, {this.line = 0, this.column = 0});

  final ErrorKind kind;

  /// What went wrong, in words.
  final String message;

  /// The line of the program the mistake is at, from 1, or 0 if it is at none.
  final int line;

  /// The column of the line, from 1, or 0.
  final int column;

  @override
  String toString() => 'AlqontrolException: $message';
}

/// Makes what the generated layer throws. The library gives no detail besides the message.
AlqontrolException makeLibraryError(layer.Status status, String message, int line, int column, String? _) {
  final kind = switch (status) {
    layer.Status.connectionError => ErrorKind.connectionError,
    layer.Status.timeout => ErrorKind.timeout,
    layer.Status.backendError => ErrorKind.backendError,
    layer.Status.invalidInput => ErrorKind.invalidInput,
    layer.Status.unsupported => ErrorKind.unsupported,
    layer.Status.internalError || layer.Status.ok => ErrorKind.internal,
  };
  return AlqontrolException(kind, message, line: line, column: column);
}
