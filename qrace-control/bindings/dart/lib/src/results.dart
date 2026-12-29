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

import 'generated/qrace_control/api.dart' as layer;
import 'generated/qrace_control/structs.dart' as structs;

/// What one acquisition measured.
final class AcquisitionResult {
  const AcquisitionResult({
    required this.protocol,
    required this.binMode,
    required this.repetitions,
    required this.values,
  });

  /// How the acquisition was made.
  final layer.AcquisitionProtocol protocol;

  /// What repeating the program did to it.
  final layer.BinMode binMode;

  /// How many repetitions the values hold: 1 if they were averaged into one.
  final int repetitions;

  /// What was measured, one repetition after the other. A value nothing was acquired for is NaN.
  final AcquiredValues values;
}

/// The values of an acquisition, of one of the classes below.
sealed class AcquiredValues {
  const AcquiredValues();
}

/// A 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged.
final class Thresholded extends AcquiredValues {
  const Thresholded(this.bits);

  final List<double> bits;
}

/// Points of the IQ plane.
final class IqPoints extends AcquiredValues {
  const IqPoints(this.points);

  final List<IqPoint> points;
}

/// A point of the IQ plane.
typedef IqPoint = ({double i, double q});

/// Counts of triggers.
final class TriggerCounts extends AcquiredValues {
  const TriggerCounts(this.counts);

  final List<double> counts;
}

/// How many repetitions had each count of triggers there was.
final class TriggerDistribution extends AcquiredValues {
  const TriggerDistribution(this.occurrences);

  /// The number of repetitions, by the count they had.
  final Map<int, int> occurrences;
}

/// Times of triggers, in nanoseconds.
final class TriggerTimes extends AcquiredValues {
  const TriggerTimes(this.times);

  final List<double> times;
}

/// For each window, the times of its triggers, in nanoseconds.
final class TimeTraces extends AcquiredValues {
  const TimeTraces(this.windows);

  final List<List<double>> windows;
}

/// Copies the results of a run out of the library, by label.
Map<String, AcquisitionResult> readResults(layer.Results results) {
  final read = <String, AcquisitionResult>{};
  for (var index = 0; index < layer.resultsGetCount(results); index++) {
    final result = layer.resultsGet(results, index);
    read[result.label!] = readResult(result);
  }
  return read;
}

/// Makes what the library has for the results of a run.
List<structs.AcquisitionResult> writeResults(Map<String, AcquisitionResult> results) {
  return [for (final MapEntry(key: label, value: result) in results.entries) _writeResult(label, result)];
}

structs.AcquisitionResult _writeResult(String label, AcquisitionResult result) {
  var kind = layer.ValuesKind.iq;
  var values = const <double>[];
  var imaginary = const <double>[];
  var counts = const <int>[];
  var occurrences = const <int>[];
  var traceEnds = const <int>[];
  switch (result.values) {
    case Thresholded(:final bits):
      (kind, values) = (layer.ValuesKind.thresholded, bits);
    case IqPoints(:final points):
      values = [for (final point in points) point.i];
      imaginary = [for (final point in points) point.q];
    case TriggerCounts(counts: final found):
      (kind, values) = (layer.ValuesKind.counts, found);
    case TriggerDistribution(occurrences: final found):
      kind = layer.ValuesKind.distribution;
      counts = [...found.keys];
      occurrences = [...found.values];
    case TriggerTimes(:final times):
      (kind, values) = (layer.ValuesKind.times, times);
    case TimeTraces(:final windows):
      kind = layer.ValuesKind.timeTraces;
      values = [for (final window in windows) ...window];
      var end = 0;
      traceEnds = [for (final window in windows) end += window.length];
  }
  // The library takes as many imaginary parts as values, or none.
  return structs.AcquisitionResult(
    label: label,
    protocol: result.protocol,
    binMode: result.binMode,
    repetitions: result.repetitions,
    kind: kind,
    values: values,
    imaginary: imaginary.isEmpty ? List.filled(values.length, 0) : imaginary,
    counts: counts,
    occurrences: occurrences,
    traceEnds: traceEnds,
  );
}

/// Makes a result of what the library has for one.
AcquisitionResult readResult(layer.AcquisitionResult result) {
  return AcquisitionResult(
    protocol: result.protocol,
    binMode: result.binMode,
    repetitions: result.repetitions,
    values: _readValues(result),
  );
}

/// Gives the values of a result as the class of their kind.
AcquiredValues _readValues(layer.AcquisitionResult result) {
  return switch (result.kind) {
    layer.ValuesKind.thresholded => Thresholded(result.values),
    layer.ValuesKind.iq => IqPoints([
      for (final (index, i) in result.values.indexed) (i: i, q: result.imaginary[index]),
    ]),
    layer.ValuesKind.counts => TriggerCounts(result.values),
    layer.ValuesKind.distribution => TriggerDistribution(
      Map.fromIterables(result.counts, result.occurrences),
    ),
    layer.ValuesKind.times => TriggerTimes(result.values),
    layer.ValuesKind.timeTraces => TimeTraces(_cutTraces(result.values, result.traceEnds)),
  };
}

/// Cuts the times of all windows, which are one after the other, where each window ends.
List<List<double>> _cutTraces(List<double> times, List<int> ends) {
  final windows = <List<double>>[];
  var start = 0;
  for (final end in ends) {
    windows.add(times.sublist(start, end));
    start = end;
  }
  return windows;
}
