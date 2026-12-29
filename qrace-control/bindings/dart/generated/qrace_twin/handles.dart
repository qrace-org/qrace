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
//
// Generated from the abi.json of qrace_twin by qrace-control-bindgen. Do not edit.

import 'dart:ffi';

import 'native.dart' as native;
import 'runtime.dart';

/// A running twin: its cluster and SPI racks, until `qrace_twin_stop`.
final class QraceControlTwin extends NativeHandle {
  QraceControlTwin(int address) : super(address, _finalizer, native.stop, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_twin_stop'));
}

/// A chip, checked: each value in its range, and its names matching.
final class Chip extends NativeHandle {
  Chip(int address) : super(address, _finalizer, native.chipFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_twin_chip_free'));
}

/// How the instruments are wired to a chip, checked as far as it can be without the chip and the
/// cluster, which starting a twin checks.
final class Wiring extends NativeHandle {
  Wiring(int address) : super(address, _finalizer, native.wiringFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_twin_wiring_free'));
}

