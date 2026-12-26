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
import { QuantumCircuit } from '@placeholder/alqontrol';

/** Two qubits that are always measured alike. */
export function newBellPair(): QuantumCircuit {
  const circuit = new QuantumCircuit(2, 2);
  circuit.h(0);
  circuit.cx(0, 1);
  circuit.measure([0, 1], [0, 1]);
  return circuit;
}
