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

import 'document.dart';
import 'generated/qrace_control/enums.dart' show Format;
import 'generated/qrace_twin/api.dart' as layer;
import 'twin_values.dart';

/// The chip a twin plays: its transmons, resonators and couplers.
final class Chip {
  Chip._(this._handle);

  /// Makes a chip of values, its parts by name.
  factory Chip({
    required Map<String, Transmon> transmons,
    required Map<String, Resonator> resonators,
    Map<String, Coupler> couplers = const {},
    bool staticZz = true,
    int? noiseSeed,
    int? fluxPhaseBins,
  }) {
    final values = makeChipValues(
      transmons,
      resonators,
      couplers,
      staticZz: staticZz,
      noiseSeed: noiseSeed,
      fluxPhaseBins: fluxPhaseBins,
    );
    return Chip._(layer.chipNew(values));
  }

  /// Reads a file whose name ends in `.toml`, `.json`, `.yaml` or `.yml`.
  factory Chip.fromFile(String path) => Chip._read(readDocument(path));

  factory Chip.fromToml(String text) => Chip._read((text: text, format: Format.toml));

  factory Chip.fromJson(String text) => Chip._read((text: text, format: Format.json));

  factory Chip._read(Document document) {
    return Chip._(layer.chipRead(document.text, _getTwinFormat(document.format)));
  }

  final layer.Chip _handle;

  /// Gives the chip as the text of JSON.
  String toJson() => layer.chipToJson(_handle)!;
}

/// What each line of a chip is wired to.
final class Wiring {
  Wiring._(this._handle);

  /// Makes a wiring of values: [drives] by transmon, [fluxes] and [biases] by coupler.
  factory Wiring({
    required Map<String, Connector> drives,
    required List<Feedline> feedlines,
    Map<String, FluxLine> fluxes = const {},
    Map<String, BiasLine> biases = const {},
    List<Crosstalk> crosstalk = const [],
    List<String> synq = const [],
  }) {
    final values = makeWiringValues(drives, feedlines, fluxes, biases, crosstalk, synq);
    return Wiring._(layer.wiringNew(values));
  }

  /// Reads a file whose name ends in `.toml`, `.json`, `.yaml` or `.yml`.
  factory Wiring.fromFile(String path) => Wiring._read(readDocument(path));

  factory Wiring.fromToml(String text) => Wiring._read((text: text, format: Format.toml));

  factory Wiring.fromJson(String text) => Wiring._read((text: text, format: Format.json));

  factory Wiring._read(Document document) {
    return Wiring._(layer.wiringRead(document.text, _getTwinFormat(document.format)));
  }

  final layer.Wiring _handle;

  /// Gives the wiring as the text of JSON.
  String toJson() => layer.wiringToJson(_handle)!;
}

/// Gives what the library knows the chip by.
layer.Chip getChipHandle(Chip chip) => chip._handle;

/// Gives what the library knows the wiring by.
layer.Wiring getWiringHandle(Wiring wiring) => wiring._handle;

/// The library and its twin each have an enum of the formats.
layer.QraceControlFormat _getTwinFormat(Format format) => layer.QraceControlFormat.values.byName(format.name);
