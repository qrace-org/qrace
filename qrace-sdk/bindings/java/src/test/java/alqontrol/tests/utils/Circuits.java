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

package alqontrol.tests.utils;

import alqontrol.QuantumCircuit;
import java.util.List;

/** Circuits that more than one test uses. */
public final class Circuits {
    private Circuits() {
    }

    /** Two qubits that are always measured alike. */
    public static QuantumCircuit newBellPair() {
        QuantumCircuit circuit = new QuantumCircuit(2, 2);
        circuit.h(0);
        circuit.cx(0, 1);
        circuit.measure(List.of(0, 1), List.of(0, 1));
        return circuit;
    }

    /** Layers of an {@code h} and a {@code t} on each qubit: a circuit whose state takes long to work out. */
    public static QuantumCircuit newLayers(int numQubits, int numLayers) {
        QuantumCircuit circuit = new QuantumCircuit(numQubits);
        for (int layer = 0; layer < numLayers; layer++) {
            for (int qubit = 0; qubit < numQubits; qubit++) {
                circuit.h(qubit);
                circuit.t(qubit);
            }
        }
        return circuit;
    }
}
