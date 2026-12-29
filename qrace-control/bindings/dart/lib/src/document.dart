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

import 'dart:io';

import 'generated/qrace_control/enums.dart';

/// The text of a file, and the format that the end of its name says it is in.
typedef Document = ({String text, Format format});

/// Reads a file whose name ends in `.json`, `.toml`, `.yaml` or `.yml`.
Document readDocument(String path) {
  final format = switch (path.split('.').last.toLowerCase()) {
    'json' => Format.json,
    'toml' => Format.toml,
    'yaml' || 'yml' => Format.yaml,
    _ => throw ArgumentError.value(path, 'path', 'ends in none of .json, .toml, .yaml and .yml'),
  };
  // Dart leaves out the byte order mark that some editors start a file with.
  return (text: File(path).readAsStringSync(), format: format);
}
