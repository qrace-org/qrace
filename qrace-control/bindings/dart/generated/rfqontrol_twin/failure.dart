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
//
// Generated from the abi.json of rfqontrol_twin by rfqontrol-bindgen. Do not edit.

import 'enums.dart';

/// A call to the library that failed.
final class RfqTwinException implements Exception {
  const RfqTwinException(this.status, this.message, this.line, this.column, this.detail);

  final Status status;
  final String message;

  /// The line and the column of a program's text the failure is at, from 1, or 0.
  final int line;
  final int column;

  /// What a program is refused for, as JSON text, if there is more to say than the message.
  final String? detail;

  @override
  String toString() => 'RfqTwinException: $message';
}
