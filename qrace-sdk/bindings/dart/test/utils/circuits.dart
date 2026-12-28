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

/// Makes a circuit that measures two entangled qubits.
QuantumCircuit makeBellPair() => QuantumCircuit(2, 2)
  ..h(0)
  ..cx(0, 1)
  ..measure([0, 1], [0, 1]);

/// Gives the values that the qubits of a circuit may have, each with how likely it is, to nine digits.
Future<Map<String, String>> getProbabilities(QuantumCircuit circuit) async {
  final likely = (await getStatevector(circuit)).probabilitiesDict();
  return {
    for (final MapEntry(key: bits, value: probability) in likely.entries)
      if (probability > 1e-9) bits: probability.toStringAsFixed(9),
  };
}
