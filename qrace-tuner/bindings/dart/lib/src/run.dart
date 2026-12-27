// This code is part of rfqontrol-tuner.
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

import 'dataset.dart';
import 'errors.dart';
import 'generated/rfqontrol_tuner/api.dart' as layer;

/// A value that a node found, and its standard error, or null if the fit gives none.
typedef Fit = ({double value, double? error});

/// What a node found of one element, by name.
typedef Fits = Map<String, Fit>;

/// What a node measured, and what it found in that.
final class NodeRun {
  const NodeRun({required this.node, required this.dataset, required this.fits, required this.failures});

  final String node;
  final Dataset dataset;

  /// What it found of each qubit or coupler that it calibrated.
  final Map<String, Fits> fits;

  /// Why each other one is not calibrated.
  final Map<String, TunerException> failures;
}

/// Analyses a recorded dataset, in a folder, for one qubit or coupler, as [node] does. It needs no instrument.
Future<Fits> analyse(String node, String folder, String element) async {
  final dataset = await layer.datasetRead(folder);
  return _copyFits(await layer.analyse(node, dataset, element));
}

/// Copies a run out of the library.
NodeRun copyRun(layer.Run handle) {
  final fits = <String, Fits>{};
  final failures = <String, TunerException>{};
  for (var index = 0; index < layer.runGetCount(handle); index++) {
    final outcome = layer.runGet(handle, index);
    if (outcome.status == layer.Status.ok) {
      fits[outcome.element!] = _copyFits(layer.runGetFits(handle, index));
    } else {
      failures[outcome.element!] = makeException(outcome.status, outcome.message!);
    }
  }
  return NodeRun(
    node: layer.runGetNode(handle)!,
    dataset: copyDataset(layer.runGetDataset(handle)),
    fits: fits,
    failures: failures,
  );
}

Fits _copyFits(layer.Fits handle) {
  final fits = <String, Fit>{};
  for (var index = 0; index < layer.fitsGetCount(handle); index++) {
    final fit = layer.fitsGet(handle, index);
    fits[fit.name!] = (value: fit.value, error: fit.hasError ? fit.error : null);
  }
  return fits;
}
