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
 * The noise of some gates or qubits, in place of that of the model it is in.
 *
 * @param gate The name of the gates it is for, such as {@code cx}, or null for every gate and for qubits that wait or
 *     are read.
 * @param qubits None for every qubit, one for that qubit, and several for the gates on exactly those.
 * @param noise What goes wrong with them. It has no {@link NoiseModel#local} of its own.
 */
public record LocalNoise(String gate, List<Integer> qubits, NoiseModel noise) {
    /** Makes the noise of some gates or qubits, with a copy of the list. */
    public LocalNoise {
        qubits = List.copyOf(qubits);
    }

    /** Makes the noise of some qubits, whatever is done to them. */
    public LocalNoise(List<Integer> qubits, NoiseModel noise) {
        this(null, qubits, noise);
    }
}
