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

/// What the package makes of the values of the library, for those that no program here measures.
library;

import 'package:qrace_control/qrace_control.dart';
import 'package:qrace_control/src/generated/qrace_control/api.dart' as layer;
import 'package:qrace_control/src/results.dart' show readResult;

import 'utils/checks.dart';

Future<void> main() async {
  await test('Times of all windows are cut where each window ends', () {
    const result = layer.AcquisitionResult(
      kind: layer.ValuesKind.timeTraces,
      values: [1, 2, 3],
      traceEnds: [2, 2, 3],
    );

    expect((readResult(result).values as TimeTraces).windows.toString() == '[[1.0, 2.0], [], [3.0]]');
  });

  await test('Counts and times are as the library gives them', () {
    const counts = layer.AcquisitionResult(kind: layer.ValuesKind.counts, values: [3, 4]);
    const times = layer.AcquisitionResult(kind: layer.ValuesKind.times, values: [1.5]);
    const distribution = layer.AcquisitionResult(
      kind: layer.ValuesKind.distribution,
      counts: [0, 2],
      occurrences: [7, 1],
    );

    expect((readResult(counts).values as TriggerCounts).counts.join(' ') == '3.0 4.0');
    expect((readResult(times).values as TriggerTimes).times.single == 1.5);
    expect((readResult(distribution).values as TriggerDistribution).occurrences.toString() == '{0: 7, 2: 1}');
  });
}
