// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

package qrace;

import qrace.generated.QraceApi;
import qrace.generated.QraceCounts;
import qrace.generated.QraceSimulationResult;
import java.util.SortedMap;

/** What a simulation counted. It holds no memory of the library's, so there is nothing to close. */
public final class SimulationResult {
    private final SortedMap<String, Long> counts;
    private final long shots;
    private final long seed;

    SimulationResult(QraceSimulationResult handle) {
        try (QraceCounts handleOfCounts = QraceApi.simulationResultGetCounts(handle)) {
            counts = Counts.read(handleOfCounts);
        }
        shots = QraceApi.simulationResultGetShots(handle);
        seed = QraceApi.simulationResultGetSeed(handle);
    }

    /** How many times the circuit was run. */
    public long shots() {
        return shots;
    }

    /** What the random numbers started from: given again, it gives the same counts again. */
    public long seed() {
        return seed;
    }

    /**
     * Gives how many shots measured each value of the bits, in the order of the values. A key has a
     * character a bit, the first bit last. The map cannot be changed.
     */
    public SortedMap<String, Long> getCounts() {
        return counts;
    }
}
