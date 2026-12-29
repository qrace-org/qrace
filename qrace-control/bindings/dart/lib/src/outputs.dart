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

import 'compiler.dart';
import 'configuration.dart';
import 'generated/qrace_control/api.dart' as layer;
import 'generated/qrace_control/enums.dart';
import 'results.dart';

/// An `output` variable of a program.
final class OutputResult {
  const OutputResult({required this.kind, required this.width, required this.shape, required this.values});

  final OutputType kind;

  /// The width in bits it is declared with, or null.
  final int? width;

  /// Empty for one value.
  final List<int> shape;

  /// The values repetition by repetition: each a `bool`, an `int` or a `double`, as [kind] says.
  final List<Object> values;
}

/// Works out the `output` variables of a program from the results of a run of it, off the event loop, and gives
/// each by its name. The other arguments are those the program was compiled with.
Future<Map<String, OutputResult>> computeOutputs(
  String program,
  Map<String, AcquisitionResult> results,
  int repetitions, {
  Map<String, Object> inputs = const {},
  Map<String, String> includes = const {},
  double? timeStep,
  DeviceConfig? device,
  LoopStrategy? loopStrategy,
}) async {
  final options = makeOptions(inputs, includes, timeStep, null, loopStrategy);
  if (device != null) {
    layer.conversionOptionsSetDevice(options, getDeviceHandle(device));
  }
  final outputs = await layer.computeOutputs(program, options, writeResults(results), repetitions);
  final read = <String, OutputResult>{};
  for (var index = 0; index < layer.outputsGetCount(outputs); index++) {
    final output = layer.outputsGet(outputs, index);
    read[output.name!] = OutputResult(
      kind: output.outputType,
      width: output.width == 0 ? null : output.width,
      shape: output.shape,
      values: switch (output.outputType) {
        OutputType.bool_ || OutputType.bit => output.bools,
        OutputType.int_ || OutputType.uint => output.integers,
        OutputType.float || OutputType.angle => output.floats,
      },
    );
  }
  return read;
}

/// Joins the bits of a register of the results into one number for each repetition: bit `k` of it is what
/// `register[k]` was measured as.
Future<List<int>> joinBits(Map<String, AcquisitionResult> results, String register) async {
  return layer.numbersGet(await layer.qbloxJoinBits(writeResults(results), register));
}
