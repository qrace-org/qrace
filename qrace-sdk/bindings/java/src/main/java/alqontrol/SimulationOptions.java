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

/**
 * How a circuit is simulated: {@code new SimulationOptions().withShots(1000)}. What is null is left to the
 * library.
 *
 * @param shots How many times the circuit is run: 1024 if left out.
 * @param seed What the random numbers start from: the same seed gives the same counts.
 * @param maxQubits The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left
 *     out, whose state takes 4 GiB.
 * @param noise How noisy the qubits are. Without it, gates and measurements are exact.
 */
public record SimulationOptions(Long shots, Long seed, Integer maxQubits, NoiseModel noise) {
    /** Leaves every option out. */
    public SimulationOptions() {
        this(null, null, null, null);
    }

    /** The same options with another number of {@link #shots}. */
    public SimulationOptions withShots(long shots) {
        return new SimulationOptions(shots, seed, maxQubits, noise);
    }

    /** The same options with another {@link #seed}. */
    public SimulationOptions withSeed(long seed) {
        return new SimulationOptions(shots, seed, maxQubits, noise);
    }

    /** The same options with other {@link #maxQubits}. */
    public SimulationOptions withMaxQubits(int maxQubits) {
        return new SimulationOptions(shots, seed, maxQubits, noise);
    }

    /** The same options with other {@link #noise}. */
    public SimulationOptions withNoise(NoiseModel noise) {
        return new SimulationOptions(shots, seed, maxQubits, noise);
    }
}
