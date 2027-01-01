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

import '../../errors.dart' show makeTwinLibraryError;
import 'enums.dart';
import 'handles.dart';
import 'structs.dart';
import 'native.dart' as native;
import 'runtime.dart';

export 'enums.dart';
export 'handles.dart';
export 'structs.dart';

/// The version of the library this was generated from.
const version = '2027.1.0-rc.6';

void check(int status) {
  if (status == 0) {
    return;
  }
  throw makeTwinLibraryError(
    Status.read(status),
    readText(native.lastErrorMessage()) ?? '',
    0,
    0,
    null,
  );
}

String? takeText(Pointer<Char> text) {
  try {
    return readText(text);
  } finally {
    native.freeString(text);
  }
}

/// Writes the values of a chip to `*values`, every one of them set that it has. Its pointers are
/// valid until the chip is freed.
ChipValues chipGetValues(Chip? chip) {
  final chipAddress = getAddress(chip);
  return runNow([chip], () => _chipGetValues(chipAddress));
}

ChipValues _chipGetValues(int chipAddress) {
  final arena = Arena();
  try {
    final chipNative = Pointer<Void>.fromAddress(chipAddress);
    final valuesNative = arena<native.ChipValues>();
    check(native.chipGetValues(chipNative, valuesNative));
    return ChipValues.read(valuesNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Makes a chip of values, and checks it as `qrace_twin_chip_read` checks one it reads. A name given
/// twice is refused. The values are copied: they may be freed once it returns.
///
/// On success `*chip` is a handle to free with `qrace_twin_chip_free`; on failure it is null.
Chip chipNew(ChipValues values) {
  return Chip(runNow([], () => _chipNew(values)));
}

int _chipNew(ChipValues values) {
  final arena = Arena();
  try {
    final valuesNative = ChipValues.copyAll([values], arena);
    final chipNative = arena<Pointer<Void>>();
    check(native.chipNew(valuesNative, chipNative));
    return chipNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Reads a chip from text of a format, and checks it: that it has the attributes of a chip and no
/// others, each of its type and in its range, and that its names match.
///
/// On success `*chip` is a handle to free with `qrace_twin_chip_free`; on failure it is null.
Chip chipRead(String? text, QraceControlFormat format) {
  return Chip(runNow([], () => _chipRead(text, format)));
}

int _chipRead(String? text, QraceControlFormat format) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final formatNative = format.value;
    final chipNative = arena<Pointer<Void>>();
    check(native.chipRead(textNative, formatNative, chipNative));
    return chipNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes a chip to `*json`, every attribute of it set. Free it with `qrace_twin_free_string`.
String? chipToJson(Chip? chip) {
  final chipAddress = getAddress(chip);
  return runNow([chip], () => _chipToJson(chipAddress));
}

String? _chipToJson(int chipAddress) {
  final arena = Arena();
  try {
    final chipNative = Pointer<Void>.fromAddress(chipAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.chipToJson(chipNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes the twin's addresses to `*addresses`. Its pointers are valid until the twin is stopped.
Addresses getAddresses(QraceControlTwin? twin) {
  final twinAddress = getAddress(twin);
  return runNow([twin], () => _getAddresses(twinAddress));
}

Addresses _getAddresses(int twinAddress) {
  final arena = Arena();
  try {
    final twinNative = Pointer<Void>.fromAddress(twinAddress);
    final addressesNative = arena<native.Addresses>();
    check(native.getAddresses(twinNative, addressesNative));
    return Addresses.read(addressesNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes the version of the library that is loaded to `*version`, as `2027.1.0-rc.6`. It may be
/// another than the one a program was compiled with. Free it with `qrace_twin_free_string`.
String? getVersion() {
  return runNow([], () => _getVersion());
}

String? _getVersion() {
  final arena = Arena();
  try {
    final versionNative = arena<Pointer<Char>>();
    check(native.getVersion(versionNative));
    return takeText(versionNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Starts the digital twin of a chip, its wiring and its instruments, on free local ports, and
/// writes its handle to `*twin`, or null if it fails. The chip and the wiring are copied: they may
/// be freed once it returns.
///
/// `options` is null for the defaults. A chip and a wiring that do not fit each other, or a module
/// that does not fit the wiring, are `QRACE_TWIN_INVALID_INPUT`.
Future<QraceControlTwin> start(Chip? chip, Wiring? wiring, Options? options) async {
  final chipAddress = getAddress(chip);
  final wiringAddress = getAddress(wiring);
  return QraceControlTwin(await runApart([chip, wiring], () => _start(chipAddress, wiringAddress, options)));
}

int _start(int chipAddress, int wiringAddress, Options? options) {
  final arena = Arena();
  try {
    final chipNative = Pointer<Void>.fromAddress(chipAddress);
    final wiringNative = Pointer<Void>.fromAddress(wiringAddress);
    final optionsNative = Options.copyAll([?options], arena);
    final twinNative = arena<Pointer<Void>>();
    check(native.start(chipNative, wiringNative, optionsNative, twinNative));
    return twinNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes the values of a wiring to `*values`. Its pointers are valid until the wiring is freed.
WiringValues wiringGetValues(Wiring? wiring) {
  final wiringAddress = getAddress(wiring);
  return runNow([wiring], () => _wiringGetValues(wiringAddress));
}

WiringValues _wiringGetValues(int wiringAddress) {
  final arena = Arena();
  try {
    final wiringNative = Pointer<Void>.fromAddress(wiringAddress);
    final valuesNative = arena<native.WiringValues>();
    check(native.wiringGetValues(wiringNative, valuesNative));
    return WiringValues.read(valuesNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Makes a wiring of values, and checks it as `qrace_twin_wiring_read` checks one it reads, as
/// `qrace_twin_chip_new` makes a chip. Free it with `qrace_twin_wiring_free`.
Wiring wiringNew(WiringValues values) {
  return Wiring(runNow([], () => _wiringNew(values)));
}

int _wiringNew(WiringValues values) {
  final arena = Arena();
  try {
    final valuesNative = WiringValues.copyAll([values], arena);
    final wiringNative = arena<Pointer<Void>>();
    check(native.wiringNew(valuesNative, wiringNative));
    return wiringNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Reads a wiring from text of a format, as `qrace_twin_chip_read` reads a chip. Its values are
/// checked as far as they can be without the chip and the cluster, which starting a twin checks.
/// Free it with `qrace_twin_wiring_free`.
Wiring wiringRead(String? text, QraceControlFormat format) {
  return Wiring(runNow([], () => _wiringRead(text, format)));
}

int _wiringRead(String? text, QraceControlFormat format) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final formatNative = format.value;
    final wiringNative = arena<Pointer<Void>>();
    check(native.wiringRead(textNative, formatNative, wiringNative));
    return wiringNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes a wiring to `*json`. Free it with `qrace_twin_free_string`.
String? wiringToJson(Wiring? wiring) {
  final wiringAddress = getAddress(wiring);
  return runNow([wiring], () => _wiringToJson(wiringAddress));
}

String? _wiringToJson(int wiringAddress) {
  final arena = Arena();
  try {
    final wiringNative = Pointer<Void>.fromAddress(wiringAddress);
    final jsonNative = arena<Pointer<Char>>();
    check(native.wiringToJson(wiringNative, jsonNative));
    return takeText(jsonNative.value);
  } finally {
    arena.freeAll();
  }
}

