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

import 'dart:math';

import 'package:alqontrol/alqontrol.dart';

import 'utils/checks.dart';
import 'utils/circuits.dart';

Future<void> main() async {
  await test('A phase is estimated', () async {
    final turn = QuantumCircuit(1)..p(3 / 8 * 2 * pi, 0);
    final start = QuantumCircuit(4)..x(3);

    expectSame(await getProbabilities(start.compose(phaseEstimation(3, turn))), {'1011': '1.000000000'});
  });

  await test('A search finds the value that is marked, from either start', () async {
    final start = QuantumCircuit(2)
      ..h(0)
      ..h(1);
    final oracle = groverOracle(['10']);

    expectSame(optimalNumIterations(numSolutions: 1, numQubits: 2), 1);
    for (final step in [groverOperator(oracle), groverOperator(oracle, statePreparation: start)]) {
      expectSame(await getProbabilities(start.compose(step)), {'10': '1.000000000'});
    }
  });

  await test('An ansatz is as in Qiskit unless told otherwise', () {
    final cost = SparsePauliOp.fromList([('IZZ', 1), ('ZZI', 1)]);

    for (final make in [realAmplitudes, efficientSu2]) {
      expectSame(make(3).toQasm(), make(3, entanglement: Entanglement.reverseLinear, reps: 3).toQasm());
    }
    expectSame(qaoaAnsatz(cost).parameters, ['beta_0', 'gamma_0']);
  });

  await test('Numbers are added and multiplied', () async {
    // a is 3, on qubits 0 and 1, and b is 2, on qubits 2 and 3.
    final numbers = QuantumCircuit(4)
      ..x(0)
      ..x(1)
      ..x(3);

    final sum = QuantumCircuit(6).compose(numbers).compose(adder(2));
    final product = QuantumCircuit(9).compose(numbers).compose(multiplier(2));

    expectSame(await getProbabilities(sum), {'010111': '1.000000000'});
    expectSame(await getProbabilities(product), {'001101011': '1.000000000'});
  });

  await test('A state that a circuit left is prepared again', () async {
    final state = await getStatevector(prepareState(const [Complex(0.6), Complex(0, 0.8)]));

    final amplitudes = (await getStatevector(prepareState(state.amplitudes()))).amplitudes();

    expectNear(amplitudes[0].real, 0.6);
    expectNear(amplitudes[1].imaginary, 0.8);
  });
}
