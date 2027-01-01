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

/// The emulator of qrace-control, run as a program of its own.
library;

import 'dart:convert';
import 'dart:io';

/// Runs an emulator of `qblox` or `spirack` while the call is made, and gives the call where it listens.
Future<void> runWithEmulator(List<String> arguments, Future<void> Function(String address) call) async {
  final target = Platform.environment['CARGO_TARGET_DIR'] ?? '../../target';
  final process = await Process.start('$target/release/qrace-instruments-emulator', arguments);
  try {
    final line = await process.stdout.transform(utf8.decoder).transform(const LineSplitter()).first;
    await call(line.trim().split(' ').last);
  } finally {
    process.kill();
    await process.exitCode;
  }
}
