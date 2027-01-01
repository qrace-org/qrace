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

import 'dart:ffi';
import 'dart:io';
import 'dart:isolate';

/// Opens a shared library of the package: the one that `dart build` or Flutter put beside the program, or else the
/// one for this system in the package.
DynamicLibrary openLibrary(String name) {
  final file = Platform.isMacOS ? 'lib$name.dylib' : 'lib$name.so';
  for (final place in [..._listPlacesBesideProgram(name, file), _findInPackage(file)]) {
    if (place != null && place.existsSync()) {
      return DynamicLibrary.open(place.path);
    }
  }
  throw UnsupportedError('there is no $file for ${Abi.current()} in qrace_control, nor beside the program');
}

/// Where `dart build` and Flutter put a library. In an app for macOS, Flutter makes it a framework.
List<File> _listPlacesBesideProgram(String name, String file) {
  final program = File(Platform.resolvedExecutable).uri;
  return [
    for (final place in ['../lib/$file', 'lib/$file', '../Frameworks/$name.framework/$name'])
      File.fromUri(program.resolve(place)),
  ];
}

File? _findInPackage(String file) {
  final uri = Uri.parse('package:qrace_control/src/native/${Abi.current()}/$file');
  try {
    final resolved = Isolate.resolvePackageUriSync(uri);
    return resolved == null ? null : File.fromUri(resolved);
  } on UnsupportedError {
    // A compiled program does not know where its packages were.
    return null;
  }
}
