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

import 'circuit.dart';
import 'generated/qrace/api.dart' as layer;
import 'observable.dart';

/// Counts what the bits of a circuit were at the end of each shot, where a device ran it. The circuit is the one
/// that ran, as `transpile` gave it.
///
/// [measured] has what each bit was measured as, by its name, `c[0]`: a 0 or a 1 for every measurement into it,
/// shot by shot, as control gives it.
Map<String, int> getCountsOfShots(QuantumCircuit circuit, Map<String, List<double>> measured) {
  final bits = layer.measuredBitsNew();
  measured.forEach((name, values) => layer.measuredBitsSet(bits, name, values));
  return readCounts(layer.getCountsOfShots(getCircuitHandle(circuit), bits));
}

/// Gives the mean of an observable over the shots that were counted. The observable is of `I` and `Z` only: a
/// count says nothing of an X or a Y.
double getExpectationValueOfCounts(Map<String, int> counts, SparsePauliOp observable) =>
    layer.getExpectationValueOfCounts(_writeCounts(counts), getObservableHandle(observable));

/// Draws counts as the text of an SVG chart: a bar for each key, as high as its count, or as the part of the shots
/// that had it if it [shouldShowProbabilities]. [scale] is how many times its own size it is shown at.
String drawHistogramSvg(
  Map<String, int> counts, {
  double scale = 1,
  layer.Theme theme = layer.Theme.light,
  bool shouldShowProbabilities = false,
}) {
  final options = _makeHistogramOptions(scale, theme, shouldShowProbabilities);
  return layer.drawHistogramSvg(_writeCounts(counts), options)!;
}

/// Draws the counts of 1 to 4 runs as one such chart, to compare them: each key has a bar of each run. [runs] has the
/// counts of each run by its name.
String drawHistogramOfRunsSvg(
  Map<String, Map<String, int>> runs, {
  double scale = 1,
  layer.Theme theme = layer.Theme.light,
  bool shouldShowProbabilities = false,
}) {
  final options = _makeHistogramOptions(scale, theme, shouldShowProbabilities);
  final named = layer.histogramRunsNew();
  runs.forEach((name, counts) => layer.histogramRunsAdd(named, name, _writeCounts(counts)));
  return layer.drawHistogramOfRunsSvg(named, options)!;
}

/// Makes a map of counts, in the order of their keys, and frees what the library has for them.
Map<String, int> readCounts(layer.Counts handle) {
  final counts = <String, int>{};
  for (var index = 0; index < layer.countsGetCount(handle); index++) {
    final item = layer.countsGet(handle, index);
    counts[item.key!] = item.count;
  }
  handle.close();
  return counts;
}

layer.Counts _writeCounts(Map<String, int> counts) {
  for (final count in counts.values) {
    RangeError.checkNotNegative(count, 'counts');
  }
  return layer.countsFromList(counts.keys.toList(), counts.values.toList());
}

layer.HistogramOptions _makeHistogramOptions(double scale, layer.Theme theme, bool shouldShowProbabilities) {
  final options = layer.histogramOptionsNew();
  layer.histogramOptionsSetScale(options, scale);
  layer.histogramOptionsSetTheme(options, theme);
  layer.histogramOptionsSetShouldShowProbabilities(options, shouldShowProbabilities);
  return options;
}
