// This code is part of alqontrol.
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

import 'dart:async';
import 'dart:io';
import 'dart:math';

import 'package:alqontrol/alqontrol.dart';

import 'utils/checks.dart';
import 'utils/circuits.dart';

/// Its state is expected to measure `cos(a) * cos(b)` of ZZ.
const _twoAngles = 'input float a; input float b; qubit[2] q; rx(a) q[0]; ry(b) q[1];';
const _mib = 1024 * 1024;

Future<void> main() async {
  await test('A Bell pair is measured alike, and a seed gives the same counts again', () async {
    final circuit = makeBellPair();

    final result = await simulate(circuit, shots: 1000);
    final again = await simulate(circuit, shots: 1000, seed: result.seed);

    expectSame(result.getCounts().keys.toList(), ['00', '11']);
    expectSame(result.getCounts().values.reduce((sum, count) => sum + count), 1000);
    expectSame(again.getCounts(), result.getCounts());
  });

  await test('Any seed there is can be given', () async {
    for (final seed in [0, -1, 0x7FFFFFFFFFFFFFFF]) {
      expectSame((await simulate(makeBellPair(), seed: seed)).seed, seed);
    }
  });

  await test('What is left out is as the library has it', () async {
    expectSame((await simulate(makeBellPair())).shots, 1024);
  });

  await test('What a simulation refuses is an error that says why', () async {
    final circuit = QuantumCircuit(2)
      ..t(0)
      ..cx(0, 1)
      ..measureAll();

    final noShots = await getThrown<AlqontrolException>(() => simulate(circuit, shots: 0));
    final noChance = await getThrown<AlqontrolException>(
      () => simulate(circuit, noise: const NoiseModel(bitFlip: 2)),
    );
    final tooLarge = await getThrown<AlqontrolException>(() => simulate(circuit, maxQubits: 1));

    expect(noShots.message.contains('needs 1 shot or more'), noShots);
    expect(noChance.message.contains('from 0 to 1, and not 2'), noChance);
    expectSame(tooLarge.kind, ErrorKind.unsupported);
  });

  await test('A circuit may be changed as soon as a long call is made', () async {
    final circuit = QuantumCircuit(2)..h(0);
    final measured = circuit.copy()..measureAll();
    final observable = SparsePauliOp.fromList([('ZZ', 1)]);
    final pair = Target(2, [(0, 1)], ['rx', 'ry', 'rz', 'cz']);

    // The library refuses to change a circuit that a call uses.
    final state = getStatevector(circuit);
    circuit.x(0);
    final value = getExpectationValue(circuit, observable);
    circuit.x(0);
    final fitted = transpile(circuit, pair);
    circuit.x(0);
    final result = simulate(measured, shots: 10);
    measured.x(0);

    expectNear((await state).probabilities()[1], 0.5);
    expectNear(await value, 0);
    expect(!(await fitted).circuit.countOps().containsKey('cz'));
    expectSame((await result).shots, 10);
  });

  await test('Other events go on while a long call runs, and may change its circuit', () async {
    final ansatz = realAmplitudes(20, reps: 10);
    final observable = SparsePauliOp.fromList([('Z' * 20, 1)]);
    final parameters = ansatz.parameters;
    var numEvents = 0;
    final timer = Timer.periodic(const Duration(milliseconds: 10), (_) => numEvents++);

    final call = getGradient(ansatz, {for (final name in parameters) name: 0.1}, observable);
    ansatz.x(0);
    expectSame([ansatz.numQubits, observable.numQubits], [20, 20]);
    final gradient = await call;
    timer.cancel();

    expectSame(gradient.length, parameters.length);
    expect(numEvents > 1, '$numEvents events');
  });

  await test('What a long call uses may be closed before it is done', () async {
    final circuit = QuantumCircuit(16)..h(0);
    final observable = SparsePauliOp.fromList([('Z' * 16, 1)]);

    final call = getExpectationValue(circuit, observable);
    final closed = [circuit.close(), observable.close()];

    expectNear(await call, 0);
    await Future.wait(closed);
  });

  await test('Some gates and qubits have noise of their own', () async {
    final circuit = QuantumCircuit(2)
      ..x(0)
      ..x(1)
      ..cx(0, 1)
      ..measureAll();
    const flip = LocalNoise(NoiseModel(bitFlip: 1), gate: 'x', qubits: [0]);
    const pair = LocalNoise(NoiseModel(depolarizingPair: 1), qubits: [1, 0]);

    final flipped = await simulate(circuit, shots: 100, noise: const NoiseModel(local: [flip]));
    final mixed = await simulate(circuit, shots: 100, noise: const NoiseModel(local: [flip, pair]));

    expectSame(flipped.getCounts()['10'], 100);
    expectSame(mixed.getCounts().length, 4);
  });

  await test('An observable is estimated on noisy qubits', () async {
    final circuit = QuantumCircuit(1)..h(0);
    final observable = SparsePauliOp.fromList([('X', 1)]);

    final value = await estimateExpectationValue(
      circuit,
      observable,
      shots: 10,
      noise: const NoiseModel(phaseFlip: 1),
    );

    expectNear(value, -1);
  });

  await test('A state goes on from a label and is measured', () async {
    final bell = await Statevector.fromLabel('+0').evolve(QuantumCircuit(2)..cx(1, 0));

    final counts = await bell.sampleCounts(1000, seed: 7);
    final (:value, state: after) = await bell.measure(qubits: [1], seed: 3);

    expectSame(counts.keys.toList(), ['00', '11']);
    expectSame(counts['00']! + counts['11']!, 1000);
    expectSame(await bell.sampleCounts(1000, seed: 7), counts);
    expectSame(after.probabilitiesDict().keys.toList(), [value * 2]);
    expectSame((await after.measure()).value, value * 2);
    expectSame(bell.probabilitiesDict().length, 2);
    final error = await getThrown<AlqontrolException>(() => Statevector.fromLabel('0x'));
    expect(error.message.contains("'0x' has 'x'"), error);
  });

  await test('A state gives its amplitudes and probabilities', () async {
    final state = await getStatevector(QuantumCircuit(2)..x(0));

    expectSame(state.numQubits, 2);
    expectSame(state.amplitudes(), const [Complex(0), Complex(1), Complex(0), Complex(0)]);
    expect(state.amplitude(1) == const Complex(1));
    expectSame(state.probabilities(), [0.0, 1.0, 0.0, 0.0]);
    expectSame(state.probabilitiesDict(), {'01': 1.0});
    final error = await getThrown<AlqontrolException>(() => state.amplitude(4));
    expect(error.message.contains('there is no amplitude 4: the state has 4'), error);
  });

  await test('A state of no qubits has one value', () async {
    expectSame((await getStatevector(QuantumCircuit())).probabilitiesDict(), {'0': 1.0});
  });

  await test('A state of many qubits gives what fits in memory and refuses the rest', () async {
    final state = await getStatevector(QuantumCircuit(21)..x(20));

    expectSame(state.probabilities().indexOf(1), 1 << 20);
    expect(state.amplitude(1 << 20) == const Complex(1));
    for (final list in [state.amplitudes, state.probabilitiesDict]) {
      final error = await getThrown<AlqontrolException>(list);
      expectSame(error.kind, ErrorKind.unsupported);
      expect(error.message.contains('for 20 qubits at most, and the state has 21'), error);
    }
  });

  await test('The memory of a state is given back once it is closed', () async {
    final circuit = QuantumCircuit(20)..h(0);
    await (await getStatevector(circuit)).close();
    final start = ProcessInfo.currentRss;

    // Each state takes 16 MiB, so all of them 800 MiB.
    for (var round = 0; round < 50; round++) {
      await (await getStatevector(circuit)).close();
    }

    final growth = (ProcessInfo.currentRss - start) ~/ _mib;
    expect(growth < 200, '$growth MiB more');
  });

  await test('An observable is asked of a state and of counts', () async {
    final state = await getStatevector(
      QuantumCircuit(2)
        ..h(0)
        ..cx(0, 1),
    );
    final observable = SparsePauliOp.fromList([('ZZ', 1), ('XX', 0.5)]);
    final parity = SparsePauliOp.fromList([('ZZ', 1)]);

    expectSame(observable.toList(), [('ZZ', 1.0), ('XX', 0.5)]);
    expectNear(state.expectationValue(observable), 1.5);
    expectNear(getExpectationValueOfCounts({'00': 60, '01': 10, '11': 30}, parity), 0.8);
  });

  await test('A gradient has a number a parameter, in the order of the circuit', () async {
    final circuit = QuantumCircuit.fromQasm(_twoAngles);
    final energy = SparsePauliOp.fromList([('ZZ', 2)]);

    final gradient = await getGradient(circuit, {'b': 0.3, 'a': 0.7}, energy);

    expectSame(gradient.length, 2);
    expectNear(gradient[0], -2 * sin(0.7) * cos(0.3), 1e-8);
    expectNear(gradient[1], -2 * cos(0.7) * sin(0.3), 1e-8);
    await getThrown<AlqontrolException>(() => getGradient(circuit, {'a': 0.7}, energy));
  });

  await test('Shots are counted under the keys of a simulation', () async {
    final circuit = makeBellPair();

    final counts = getCountsOfShots(circuit, {
      'c[0]': [0, 1, 1],
      'c[1]': [0, 1, 0],
    });

    expectSame(counts, {'00': 1, '01': 1, '11': 1});
    final error = await getThrown<AlqontrolException>(
      () => getCountsOfShots(circuit, {
        'c[0]': [double.nan],
        'c[1]': [0],
      }),
    );
    expect(error.message.contains("the bit 'c[0]' has the value NaN"), error);
  });
}
