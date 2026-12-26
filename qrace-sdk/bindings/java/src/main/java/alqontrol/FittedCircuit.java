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

package alqontrol;

import java.util.List;

/**
 * A circuit that is fitted to a device. Closing it closes its circuit.
 *
 * @param circuit What the device runs, on its hardware qubits.
 * @param initialLayout The qubit of the target each qubit of the circuit starts on.
 * @param finalLayout The qubit of the target each qubit of the circuit ends on.
 */
public record FittedCircuit(QuantumCircuit circuit, List<Integer> initialLayout, List<Integer> finalLayout)
    implements AutoCloseable {
    /** Gives the memory of the circuit back now. */
    @Override
    public void close() {
        circuit.close();
    }
}
