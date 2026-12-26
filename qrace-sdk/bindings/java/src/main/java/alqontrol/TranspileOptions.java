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
import java.util.Objects;

/**
 * How a circuit is fitted to a device: {@code new TranspileOptions().withOptimizationLevel(3)}. What is null is
 * left to the library.
 *
 * @param optimizationLevel How much is done to make the circuit short, from 0 to 3: 2 if left out.
 * @param initialLayout The qubit of the target each qubit of the circuit starts on: chosen if left out.
 * @param shouldResetQubits Whether the circuit starts by resetting the qubits it uses, which a device starts a
 *     shot with as the last one left them: true if left out.
 */
public record TranspileOptions(
    Integer optimizationLevel,
    List<Integer> initialLayout,
    Boolean shouldResetQubits) {
    /** Keeps a copy of the layout, which cannot be changed. */
    public TranspileOptions {
        if (initialLayout != null) {
            for (Integer qubit : initialLayout) {
                Objects.requireNonNull(qubit, "initialLayout");
            }
            initialLayout = List.copyOf(initialLayout);
        }
    }

    /** Leaves every option out. */
    public TranspileOptions() {
        this(null, null, null);
    }

    /** The same options with another {@link #optimizationLevel}. */
    public TranspileOptions withOptimizationLevel(int optimizationLevel) {
        return new TranspileOptions(optimizationLevel, initialLayout, shouldResetQubits);
    }

    /** The same options with another {@link #initialLayout}. */
    public TranspileOptions withInitialLayout(List<Integer> initialLayout) {
        return new TranspileOptions(optimizationLevel, initialLayout, shouldResetQubits);
    }

    /** The same options with another answer to {@link #shouldResetQubits}. */
    public TranspileOptions withShouldResetQubits(boolean shouldResetQubits) {
        return new TranspileOptions(optimizationLevel, initialLayout, shouldResetQubits);
    }
}
