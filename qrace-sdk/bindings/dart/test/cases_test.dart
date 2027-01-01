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

import 'package:qrace/qrace.dart';

import 'utils/checks.dart';

/// How far apart two numbers may be that are the same, as their last digits differ between processors.
const _tolerance = 1e-9;

typedef Json = Map<String, Object?>;

/// Every case that all languages share comes to what is expected of it.
Future<void> main() async {
  final folder = Platform.script.resolve('../../cases/');
  final cases = _readJson(folder, 'cases.json') as List<Object?>;
  final expected = _readJson(folder, 'expected.json') as Json;

  await test('Every expectation is of a case', () {
    expectSame(_sort(cases.cast<Json>().map((testCase) => testCase['name'])), _sort(expected.keys));
  });
  for (final testCase in cases.cast<Json>()) {
    final name = testCase['name'] as String;
    await test(name, () async {
      final outcome = await _getOutcomeOrError(testCase, folder);
      _expectSameValues(outcome, expected[name], name);
    });
  }
}

Object? _readJson(Uri folder, String file) =>
    jsonDecode(File.fromUri(folder.resolve(file)).readAsStringSync());

/// Stops the test unless two values are the same, but for the last digits of their numbers.
void _expectSameValues(Object? actual, Object? expected, String place) {
  switch (expected) {
    case Map():
      final found = actual as Map;
      expectSame('$place: ${_sort(found.keys)}', '$place: ${_sort(expected.keys)}');
      expected.forEach((key, value) => _expectSameValues(found[key], value, '$place, $key'));
    case List():
      final found = actual as List;
      expectSame('$place: ${found.length}', '$place: ${expected.length}');
      for (final (index, value) in expected.indexed) {
        _expectSameValues(found[index], value, '$place, $index');
      }
    case num():
      expect(
        actual is num && (actual - expected).abs() <= _tolerance,
        '$place: expected $expected, and it is $actual',
      );
    default:
      expect(actual == expected, '$place: expected $expected, and it is $actual');
  }
}

List<String> _sort(Iterable<Object?> keys) => keys.cast<String>().toList()..sort();

Future<Json> _getOutcomeOrError(Json testCase, Uri folder) async {
  try {
    return await _getOutcome(testCase, folder);
  } on QraceException catch (error) {
    final kind = switch (error.kind) {
      ErrorKind.invalidInput => 'invalid input',
      ErrorKind.unsupported => 'unsupported',
      ErrorKind.internal => 'internal error',
      ErrorKind.connectionError => 'connection error',
      ErrorKind.timeout => 'timeout',
      ErrorKind.backendError => 'backend error',
    };
    return {
      'error': {'kind': kind, 'line': error.line, 'column': error.column, 'message': error.message},
    };
  }
}

/// Gives all that is known of a case, by name.
Future<Json> _getOutcome(Json testCase, Uri folder) async {
  if (testCase['counts'] case final List<Object?> counts) {
    return _describeCounts({
      for (final pair in _readPairs(counts)) pair[0] as String: pair[1] as int,
    }, testCase);
  }
  final outcome = _writePrograms(testCase);
  final unassigned = _makeCircuit(testCase, folder);
  final values = _readValues(testCase['values']);
  final circuit = unassigned.assignParameters(values);
  if (testCase['calls_on_copy'] case final List<Object?> calls) {
    final copy = unassigned.copy();
    _makeCalls(copy, calls);
    outcome['qasm_of_copy'] = copy.toQasm();
  }
  if (testCase['combinations'] case final List<Object?> combinations) {
    outcome['combinations'] = [
      for (final combination in combinations.cast<Json>()) _combine(unassigned, combination).toQasm(),
    ];
  }
  outcome.addAll(_describeCircuit(unassigned));
  if (testCase['has_gradient'] == true) {
    outcome['gradient'] = await getGradient(unassigned, values, _makeObservable(testCase['observable']));
  }
  outcome
    ..addAll(_drawCircuit(circuit, testCase))
    ..addAll(_measureSize(circuit));
  if (testCase['run'] != null) {
    outcome.addAll(await _runCircuit(circuit, testCase));
  }
  if (testCase['has_state'] == true) {
    outcome.addAll(await _describeState(circuit, testCase));
  }
  if (testCase['has_expectation_value'] == true) {
    outcome['expectation_value'] = await getExpectationValue(
      circuit,
      _makeObservable(testCase['observable']),
    );
  }
  if (testCase['measured'] case final Json measured) {
    final counts = getCountsOfShots(circuit, {
      for (final MapEntry(key: bit, value: shots) in measured.entries) bit: _readDoubles(shots),
    });
    outcome['counts_of_shots'] = _writePairs(counts);
  }
  if (testCase['fit'] case final Json fit) {
    outcome['fitted'] = await _fitCircuit(circuit, fit, testCase, folder);
  }
  return outcome;
}

/// Writes the program of the case, formatted and as OpenQASM 3, if it is asked for so, and works out its search.
Json _writePrograms(Json testCase) {
  final search = testCase['search'] as Json?;
  return {
    if (testCase['is_formatted'] == true) 'formatted': formatQasm(testCase['qasm'] as String),
    if (testCase['is_converted'] == true) 'converted': convertQasm2(testCase['qasm'] as String),
    if (search != null)
      'optimal_num_iterations': optimalNumIterations(
        numSolutions: search['num_solutions'] as int,
        numQubits: search['num_qubits'] as int,
      ),
  };
}

QuantumCircuit _makeCircuit(Json testCase, Uri folder) {
  final circuit = _startCircuit(testCase, folder);
  _makeCalls(circuit, testCase['calls'] as List<Object?>? ?? []);
  return circuit;
}

QuantumCircuit _startCircuit(Json testCase, Uri folder) {
  if (testCase['qasm'] case final String qasm) {
    return QuantumCircuit.fromQasm(qasm);
  }
  if (testCase['qasm_file'] case final String file) {
    return QuantumCircuit.fromQasmFile(folder.resolve(file).toFilePath());
  }
  if (testCase['algorithm'] case final Json algorithm) {
    return _makeAlgorithm(algorithm);
  }
  final size = testCase['circuit'] as Json;
  return QuantumCircuit(size['qubits'] as int? ?? 0, size['clbits'] as int? ?? 0);
}

QuantumCircuit _makeAlgorithm(Json algorithm) {
  final numQubits = algorithm['num_qubits'] as int? ?? 0;
  final name = algorithm['name'] as String;
  switch (name) {
    case 'qft':
      return qft(numQubits);
    case 'adder':
      return adder(numQubits);
    case 'multiplier':
      return multiplier(numQubits);
    case 'phase_estimation':
      return phaseEstimation(numQubits, QuantumCircuit.fromQasm(algorithm['unitary'] as String));
    case 'grover_oracle':
      return groverOracle((algorithm['marked_states'] as List<Object?>).cast<String>());
    case 'grover_operator':
      final start = algorithm['state_preparation'] as String?;
      return groverOperator(
        QuantumCircuit.fromQasm(algorithm['oracle'] as String),
        statePreparation: start == null ? null : QuantumCircuit.fromQasm(start),
      );
    case 'real_amplitudes' || 'efficient_su2':
      return _makeAnsatz(name == 'efficient_su2' ? efficientSu2 : realAmplitudes, numQubits, algorithm);
    case 'qaoa_ansatz':
      final cost = _makeObservable(algorithm['cost_operator']);
      final reps = algorithm['reps'] as int?;
      return reps == null ? qaoaAnsatz(cost) : qaoaAnsatz(cost, reps: reps);
    case 'prepare_state':
      return prepareState([
        for (final pair in _readPairs(algorithm['amplitudes']))
          Complex(_readDouble(pair[0]), _readDouble(pair[1])),
      ]);
    default:
      throw StateError("there is no ready-made circuit '$name'");
  }
}

/// Makes an ansatz with what the case says of its layers, or as it is unless told otherwise.
QuantumCircuit _makeAnsatz(
  QuantumCircuit Function(int numQubits, {Entanglement entanglement, int reps}) make,
  int numQubits,
  Json algorithm,
) {
  final entanglement = switch (algorithm['entanglement']) {
    'reverse_linear' => Entanglement.reverseLinear,
    'linear' => Entanglement.linear,
    'circular' => Entanglement.circular,
    'full' => Entanglement.full,
    null => null,
    final other => throw StateError("there is no entanglement '$other'"),
  };
  final reps = algorithm['reps'] as int?;
  return entanglement == null || reps == null
      ? make(numQubits)
      : make(numQubits, entanglement: entanglement, reps: reps);
}

void _makeCalls(QuantumCircuit circuit, List<Object?> calls) {
  for (final call in calls.cast<Json>()) {
    _makeCall(circuit, call);
  }
}

void _makeCall(QuantumCircuit circuit, Json call) {
  final params = _readDoubles(call['params'] ?? <Object?>[]);
  final qubits = _readInts(call['qubits'] ?? <Object?>[]);
  switch (call['method']) {
    case 'add_quantum_register':
      circuit.addQuantumRegister(call['size'] as int, call['name'] as String);
    case 'add_classical_register':
      circuit.addClassicalRegister(call['size'] as int, call['name'] as String);
    case 'measure':
      circuit.measure(qubits, _readInts(call['clbits']));
    case 'measure_all':
      circuit.measureAll();
    case 'reset':
      circuit.reset(qubits.single);
    case 'barrier':
      circuit.barrier(qubits);
    case 'delay':
      circuit.delay(params.single, qubits, call['unit'] as String);
    case 'append':
      circuit.append(call['name'] as String, params, qubits);
    case final method:
      Function.apply(_getGate(circuit, method as String), [...params, ...qubits]);
  }
}

/// Finds a method by its name, as Dart cannot without mirrors.
Function _getGate(QuantumCircuit circuit, String name) => switch (name) {
  'h' => circuit.h,
  'x' => circuit.x,
  'y' => circuit.y,
  'z' => circuit.z,
  's' => circuit.s,
  'sdg' => circuit.sdg,
  't' => circuit.t,
  'tdg' => circuit.tdg,
  'sx' => circuit.sx,
  'id' => circuit.id,
  'p' => circuit.p,
  'rx' => circuit.rx,
  'ry' => circuit.ry,
  'rz' => circuit.rz,
  'u' => circuit.u,
  'cx' => circuit.cx,
  'cy' => circuit.cy,
  'cz' => circuit.cz,
  'ch' => circuit.ch,
  'cp' => circuit.cp,
  'crx' => circuit.crx,
  'cry' => circuit.cry,
  'crz' => circuit.crz,
  'cu' => circuit.cu,
  'swap' => circuit.swap,
  'ccx' => circuit.ccx,
  'cswap' => circuit.cswap,
  _ => throw StateError("a circuit has no method '$name'"),
};

QuantumCircuit _combine(QuantumCircuit circuit, Json combination) {
  switch (combination['method']) {
    case 'compose':
      return circuit.compose(
        QuantumCircuit.fromQasm(combination['qasm'] as String),
        qubits: _readInts(combination['qubits'] ?? <Object?>[]),
        clbits: _readInts(combination['clbits'] ?? <Object?>[]),
      );
    case 'inverse':
      return circuit.inverse();
    case 'control':
      return circuit.control(combination['num_ctrl_qubits'] as int);
    case 'power':
      return circuit.power(combination['exponent'] as int);
    case final method:
      throw StateError("no circuit is made of others by '$method'");
  }
}

Json _describeCircuit(QuantumCircuit circuit) => {
  'qasm': circuit.toQasm(),
  'num_qubits': circuit.numQubits,
  'num_clbits': circuit.numClbits,
  'qregs': [
    for (final register in circuit.qregs) [register.name, register.size],
  ],
  'cregs': [
    for (final register in circuit.cregs) [register.name, register.size],
  ],
  'parameters': circuit.parameters,
};

Json _drawCircuit(QuantumCircuit circuit, Json testCase) => {
  'text': circuit.draw(),
  'svg': circuit.drawSvg(),
  'latex': circuit.drawLatex(),
  'drawings': [
    for (final drawing in (testCase['drawings'] as List<Object?>? ?? []).cast<Json>())
      _drawAs(circuit, drawing),
  ],
};

String _drawAs(QuantumCircuit circuit, Json drawing) {
  final fold = drawing['fold'] as int?;
  return switch (drawing['output']) {
    'text' => circuit.draw(fold: fold),
    'svg' => circuit.drawSvg(
      fold: fold,
      width: (drawing['width'] as num?)?.toDouble(),
      scale: _readScale(drawing),
      theme: _readTheme(drawing),
    ),
    'latex' => circuit.drawLatex(fold: fold),
    final output => throw StateError("a circuit is not drawn as '$output'"),
  };
}

Json _measureSize(QuantumCircuit circuit) => {
  'depth': circuit.depth(),
  'size': circuit.size(),
  'count_ops': _writePairs(circuit.countOps()),
};

Future<Json> _runCircuit(QuantumCircuit circuit, Json testCase) async {
  final options = testCase['run'] as Json;
  final result = await simulate(
    circuit,
    shots: options['shots'] as int,
    seed: options['seed'] as int,
    maxQubits: options['max_qubits'] as int?,
    noise: _readNoise(options['noise'] as Json?),
  );
  return {'shots': result.shots, 'seed': result.seed, ..._describeCounts(result.getCounts(), testCase)};
}

NoiseModel? _readNoise(Json? noise) {
  if (noise == null) {
    return null;
  }
  final relaxation = noise['relaxation'] as Json?;
  return NoiseModel(
    bitFlip: _readDouble(noise['bit_flip'] ?? 0),
    phaseFlip: _readDouble(noise['phase_flip'] ?? 0),
    depolarizing: _readDouble(noise['depolarizing'] ?? 0),
    depolarizingTwoQubit: _readDouble(noise['depolarizing_two_qubit'] ?? 0),
    readout0As1: _readDouble(noise['readout_0_as_1'] ?? 0),
    readout1As0: _readDouble(noise['readout_1_as_0'] ?? 0),
    relaxation: relaxation == null
        ? null
        : Relaxation(
            t1: _readDouble(relaxation['t1']),
            t2: _readDouble(relaxation['t2']),
            gateSeconds: _readDouble(relaxation['gate_seconds']),
          ),
  );
}

Json _describeCounts(Map<String, int> counts, Json testCase) {
  final histogram = testCase['histogram'] as Json? ?? {};
  final outcome = <String, Object?>{
    'counts': _writePairs(counts),
    'histogram': drawHistogramSvg(
      counts,
      scale: _readScale(histogram),
      theme: _readTheme(histogram),
      shouldShowProbabilities: histogram['should_show_probabilities'] as bool? ?? false,
    ),
  };
  if (testCase['observable'] != null) {
    final observable = _makeObservable(testCase['observable']);
    outcome.addAll(_describeObservable(observable));
    outcome['expectation_value_of_counts'] = getExpectationValueOfCounts(counts, observable);
  }
  return outcome;
}

SparsePauliOp _makeObservable(Object? list) =>
    SparsePauliOp.fromList([for (final pair in _readPairs(list)) (pair[0] as String, _readDouble(pair[1]))]);

Json _describeObservable(SparsePauliOp observable) => {
  'observable': [
    for (final (label, coefficient) in observable.toList()) [label, coefficient],
  ],
  'num_qubits_of_observable': observable.numQubits,
};

Future<Json> _describeState(QuantumCircuit circuit, Json testCase) async {
  final state = await getStatevector(circuit);
  final outcome = <String, Object?>{
    'amplitudes': [
      for (final amplitude in state.amplitudes()) [amplitude.real, amplitude.imaginary],
    ],
    'probabilities': state.probabilities(),
    'probabilities_dict': _writePairs(state.probabilitiesDict()),
  };
  if (testCase['observable'] != null) {
    final observable = _makeObservable(testCase['observable']);
    outcome.addAll(_describeObservable(observable));
    outcome['expectation_value_of_state'] = state.expectationValue(observable);
  }
  return outcome;
}

/// Gives what a circuit is once it is fitted. Its program is not in it: the last digits of its angles differ
/// between processors.
Future<Json> _fitCircuit(QuantumCircuit circuit, Json fit, Json testCase, Uri folder) async {
  final target = _makeTarget(fit, folder);
  final layout = fit['initial_layout'];
  final fitted = await transpile(
    circuit,
    target,
    optimizationLevel: fit['optimization_level'] as int? ?? 2,
    initialLayout: layout == null ? null : _readInts(layout),
    shouldResetQubits: fit['should_reset_qubits'] as bool? ?? true,
  );
  return {
    'qubits': target.qubits,
    'coupling_map': [
      for (final (qubit1, qubit2) in target.couplingMap) [qubit1, qubit2],
    ],
    'initial_layout': fitted.initialLayout,
    'final_layout': fitted.finalLayout,
    ..._measureSize(fitted.circuit),
    if (testCase['run'] != null) ...await _runCircuit(fitted.circuit, testCase),
  };
}

Target _makeTarget(Json fit, Uri folder) {
  if (fit['device_config'] case final String file) {
    return Target.fromDeviceConfig(File.fromUri(folder.resolve(file)).readAsStringSync());
  }
  return Target(fit['num_qubits'] as int, [
    for (final pair in _readPairs(fit['coupling_map'])) (pair[0] as int, pair[1] as int),
  ], (fit['basis_gates'] as List<Object?>).cast<String>());
}

double _readScale(Json options) => _readDouble(options['scale'] ?? 1);

Theme _readTheme(Json options) => Theme.values.byName(options['theme'] as String? ?? 'light');

Map<String, double> _readValues(Object? values) => {
  for (final MapEntry(:key, :value) in ((values as Json?) ?? {}).entries) key: _readDouble(value),
};

double _readDouble(Object? value) => (value as num).toDouble();

List<double> _readDoubles(Object? values) => (values as List<Object?>).map(_readDouble).toList();

List<int> _readInts(Object? values) => (values as List<Object?>).cast<int>();

List<List<Object?>> _readPairs(Object? pairs) => (pairs as List<Object?>).cast<List<Object?>>();

/// Writes a map as pairs, which have an order in JSON.
List<List<Object>> _writePairs(Map<String, Object> values) => [
  for (final MapEntry(:key, :value) in values.entries) [key, value],
];
