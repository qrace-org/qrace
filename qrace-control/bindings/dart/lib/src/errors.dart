// This code is part of rfqontrol.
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

import 'generated/rfqontrol/enums.dart' as layer;
import 'generated/rfqontrol_twin/enums.dart' as twin_layer;

/// What went wrong, as a program may want to tell it apart.
enum ErrorKind {
  /// An instrument could not be reached, or a twin could not listen.
  connection,

  /// An instrument took longer than it was given.
  timeout,

  /// An instrument answered what it should not have.
  protocol,

  /// An instrument says that something went wrong.
  instrument,

  /// What is asked is not supported.
  unsupported,

  /// A value cannot be used, or a program has a mistake in it.
  invalidInput,

  /// It was stopped before it was done.
  stopped,

  /// A fault of rfqontrol's own.
  internal,
}

/// The library refused what it was asked, or an instrument failed.
final class RfqontrolException implements Exception {
  const RfqontrolException(this.kind, this.message, {this.line = 0, this.column = 0, this.detail});

  final ErrorKind kind;

  /// What went wrong, in words.
  final String message;

  /// The line of the program the mistake is at, from 1, or 0 if it is at none.
  final int line;

  /// The column of the line, from 1, or 0.
  final int column;

  /// What a program is refused for, as the text of JSON, if there is more to say than the message.
  final String? detail;

  @override
  String toString() => 'RfqontrolException: $message';
}

/// Makes what the generated layer of the library throws.
RfqontrolException makeLibraryError(
  layer.Status status,
  String message,
  int line,
  int column,
  String? detail,
) {
  final kind = switch (status) {
    layer.Status.connectionError => ErrorKind.connection,
    layer.Status.timeout => ErrorKind.timeout,
    layer.Status.protocolError => ErrorKind.protocol,
    layer.Status.instrumentError => ErrorKind.instrument,
    layer.Status.unsupported => ErrorKind.unsupported,
    layer.Status.invalidInput => ErrorKind.invalidInput,
    layer.Status.stopped => ErrorKind.stopped,
    layer.Status.internalError || layer.Status.ok => ErrorKind.internal,
  };
  return RfqontrolException(kind, message, line: line, column: column, detail: detail);
}

/// Makes what the generated layer of the twin throws.
RfqontrolException makeTwinLibraryError(
  twin_layer.Status status,
  String message,
  int line,
  int column,
  String? detail,
) {
  final kind = switch (status) {
    twin_layer.Status.invalidInput => ErrorKind.invalidInput,
    twin_layer.Status.listenError => ErrorKind.connection,
    twin_layer.Status.internalError || twin_layer.Status.ok => ErrorKind.internal,
  };
  return RfqontrolException(kind, message, line: line, column: column, detail: detail);
}
