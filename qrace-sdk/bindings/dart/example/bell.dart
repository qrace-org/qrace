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

/// Builds a Bell pair, draws it, and measures it a thousand times.
Future<void> main() async {
  final circuit = QuantumCircuit(2, 2)
    ..h(0)
    ..cx(0, 1)
    ..measure([0, 1], [0, 1]);
  print(circuit.draw());

  final result = await simulate(circuit, shots: 1000, seed: 7);
  result.getCounts().forEach((bits, count) => print('$bits: $count'));

  print(circuit.toQasm());
}
