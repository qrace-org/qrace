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

import 'compiler.dart';
import 'generated/qrace_control/api.dart' as layer;

/// A register that a program declares.
typedef RegisterSummary = ({String name, int size, bool isGlobal});

/// A `defcal` of a program.
typedef CalibrationSummary = ({String name, List<String> qubits, int argumentCount, bool hasResult});

/// An `extern` of a program.
typedef ExternSummary = ({String name, int argumentCount});

/// What a program declares. [highestHardwareQubit] is null if it names none, and [frames] are their names.
typedef ProgramSummary = ({
  List<RegisterSummary> qubitRegisters,
  List<RegisterSummary> bitRegisters,
  int? highestHardwareQubit,
  List<CalibrationSummary> calibrations,
  List<ExternSummary> externs,
  List<String> frames,
});

/// Reads what a program, and the files it includes, declare, without converting it. Registers of any size are
/// reported, and what a conversion would refuse is not looked for.
Future<ProgramSummary> inspectProgram(String program, {Map<String, String> includes = const {}}) async {
  final options = makeOptions(const {}, includes, null, null);
  final read = jsonDecode((await layer.qasmInspect(program, options))!) as Map<String, dynamic>;
  List<T> readEach<T>(String key, T Function(dynamic) readOne) => [
    for (final each in read[key] as List) readOne(each),
  ];
  RegisterSummary readRegister(dynamic each) =>
      (name: each['name'] as String, size: each['size'] as int, isGlobal: each['is_global'] as bool);
  return (
    qubitRegisters: readEach('qubit_registers', readRegister),
    bitRegisters: readEach('bit_registers', readRegister),
    highestHardwareQubit: read['highest_hardware_qubit'] as int?,
    calibrations: readEach(
      'calibrations',
      (each) => (
        name: each['name'] as String,
        qubits: (each['qubits'] as List).cast<String>(),
        argumentCount: each['argument_count'] as int,
        hasResult: each['has_result'] as bool,
      ),
    ),
    externs: readEach(
      'externs',
      (each) => (name: each['name'] as String, argumentCount: each['argument_count'] as int),
    ),
    frames: (read['frames'] as List).cast<String>(),
  );
}
