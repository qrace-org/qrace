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

import 'dart:convert';
import 'dart:io';

import 'generated/qrace_control/api.dart' as layer;
import 'generated/qrace_control/enums.dart' show Format;
import 'generated/qrace_control/handles.dart' as handles;
import 'generated/qrace_control/structs.dart' as structs;

/// The samples a program plays or weighs with, each from -1 to 1, and the [index] the program refers to them by.
/// Left out, the cluster picks one.
final class Waveform {
  const Waveform(this.data, {this.index});

  final List<double> data;
  final int? index;
}

/// An acquisition a program makes into [numBins] bins, and the [index] the program refers to it by.
final class AcquisitionSpec {
  const AcquisitionSpec(this.numBins, {this.index});

  final int numBins;
  final int? index;
}

/// What one sequencer runs: its program in Q1ASM and, by name, its waveforms, weights and acquisitions.
final class Sequence {
  const Sequence(
    this.program, {
    this.waveforms = const {},
    this.weights = const {},
    this.acquisitions = const {},
  });

  /// Reads a sequence file of `qblox-instruments`.
  factory Sequence.fromFile(String path) => Sequence.fromJson(File(path).readAsStringSync());

  factory Sequence.fromJson(String text) {
    // The library reads it first, as it refuses what `jsonDecode` would drop or merge without a word.
    layer.sequenceRead(text, Format.json).close();
    final fields = jsonDecode(text) as Map<String, Object?>;
    return Sequence(
      fields['program'] as String,
      waveforms: _readWaveforms(fields['waveforms']),
      weights: _readWaveforms(fields['weights']),
      acquisitions: {
        for (final MapEntry(key: name, value: spec) in _readEntries(fields['acquisitions']))
          name: AcquisitionSpec(spec['num_bins'] as int, index: spec['index'] as int?),
      },
    );
  }

  final String program;
  final Map<String, Waveform> waveforms;
  final Map<String, Waveform> weights;
  final Map<String, AcquisitionSpec> acquisitions;
}

/// Copies a sequence into the library. Close what it gives.
handles.Sequence makeSequenceHandle(Sequence sequence) {
  return layer
      .sequenceNew(sequence.program, _writeWaveforms(sequence.waveforms), _writeWaveforms(sequence.weights), [
        for (final MapEntry(key: name, value: spec) in sequence.acquisitions.entries)
          structs.AcquisitionSpec(name: name, numBins: spec.numBins, index_: spec.index),
      ]);
}

Iterable<MapEntry<String, Map<String, Object?>>> _readEntries(Object? object) {
  final entries = (object ?? const <String, Object?>{}) as Map<String, Object?>;
  return entries.entries.map((entry) => MapEntry(entry.key, entry.value as Map<String, Object?>));
}

Map<String, Waveform> _readWaveforms(Object? object) {
  return {
    for (final MapEntry(key: name, value: waveform) in _readEntries(object))
      name: Waveform([
        for (final sample in waveform['data'] as List<Object?>) (sample as num).toDouble(),
      ], index: waveform['index'] as int?),
  };
}

List<structs.Waveform> _writeWaveforms(Map<String, Waveform> waveforms) {
  return [
    for (final MapEntry(key: name, value: waveform) in waveforms.entries)
      structs.Waveform(name: name, data: waveform.data, index_: waveform.index),
  ];
}
