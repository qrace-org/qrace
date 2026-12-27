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

import 'package:alqontrol/alqontrol.dart';

import 'utils/checks.dart';
import 'utils/circuits.dart';

Future<void> main() async {
  final line = Target(3, [(0, 1), (1, 2)], ['rx', 'ry', 'rz', 'cz']);

  await test('A target says what it is', () {
    expectSame(line.qubits, [0, 1, 2]);
    expectSame(line.couplingMap, [(0, 1), (1, 2)]);
  });

  await test('A circuit is fitted, and measures what it did', () async {
    final circuit = QuantumCircuit(3)
      ..h(0)
      ..cx(0, 1)
      ..cx(0, 2)
      ..measureAll();

    final fitted = await transpile(circuit, line);

    final gates = {'rx', 'ry', 'rz', 'cz', 'measure', 'reset', 'barrier'};
    expectSame((await simulate(fitted.circuit)).getCounts().keys.toList(), ['000', '111']);
    expectSame(fitted.circuit.countOps().keys.toSet().difference(gates), <String>{});
    expectSame(fitted.finalLayout.toSet().length, 3);
  });

  await test('A circuit starts on the qubits it is told to, and without a reset', () async {
    final circuit = QuantumCircuit(2)..cz(0, 1);

    final fitted = await transpile(circuit, line, initialLayout: [2, 1], shouldResetQubits: false);

    expectSame(fitted.initialLayout, [2, 1]);
    expectSame(fitted.circuit.countOps(), {'cz': 1});
  });

  await test('A level there is not is refused', () async {
    await getThrown<AlqontrolException>(() => transpile(makeBellPair(), line, optimizationLevel: 4));
    await getThrown<RangeError>(() => transpile(makeBellPair(), line, optimizationLevel: 256));
  });
}
