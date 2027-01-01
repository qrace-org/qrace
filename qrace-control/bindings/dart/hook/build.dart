// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2027
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

/// Gives Dart and Flutter the shared libraries of the package, which they put beside a program that they build.
library;

import 'dart:io';

import 'package:code_assets/code_assets.dart';
import 'package:hooks/hooks.dart';

const _libraries = ['qrace_control_ffi', 'qrace_twin_ffi'];

Future<void> main(List<String> arguments) => build(arguments, _addLibraries);

Future<void> _addLibraries(BuildInput input, BuildOutputBuilder output) async {
  // A build for the web has no shared libraries.
  if (!input.config.buildCodeAssets) {
    return;
  }
  final code = input.config.code;
  final system = '${code.targetOS}_${code.targetArchitecture}';
  for (final library in _libraries) {
    final path = 'src/native/$system/${code.targetOS.dylibFileName(library)}';
    final file = input.packageRoot.resolve('lib/$path');
    if (!File.fromUri(file).existsSync()) {
      throw UnsupportedError('qrace_control has no library for $system');
    }
    output.dependencies.add(file);
    output.assets.code.add(
      CodeAsset(package: input.packageName, name: path, linkMode: DynamicLoadingBundled(), file: file),
    );
  }
}
