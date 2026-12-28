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

import 'dart:async';
import 'dart:convert';
import 'dart:io';

/// A stand-in for a server that knows quantum computers, `crates/remote/stand-in`, which runs until it is
/// stopped.
final class StandIn {
  StandIn._(this._process, this.url);

  final Process _process;

  final String url;

  /// Starts one, and waits for it to say where it is.
  static Future<StandIn> start() async {
    final process = await Process.start('cargo', [
      'run',
      '--quiet',
      '--release',
      '--locked',
      '--package',
      'alqontrol-stand-in',
    ], workingDirectory: '../..');
    final errors = stderr.addStream(process.stderr);
    final url = await process.stdout.transform(utf8.decoder).transform(const LineSplitter()).first;
    unawaited(errors);
    return StandIn._(process, url);
  }

  /// Ends its input, at which it stops.
  Future<void> stop() async {
    await _process.stdin.close();
    await _process.exitCode;
  }
}
