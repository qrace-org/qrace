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

import alqontrol.generated.AlqApi;
import alqontrol.generated.AlqCounts;
import alqontrol.generated.AlqJobResult;
import java.util.ArrayList;
import java.util.List;
import java.util.SortedMap;

/** What the circuits of a job measured. It holds no memory of the library's, so there is nothing to close. */
public final class JobResult {
    private final List<SortedMap<String, Long>> counts = new ArrayList<>();
    private final long shots;

    JobResult(AlqJobResult handle) {
        shots = AlqApi.jobResultGetShots(handle);
        long circuitCount = AlqApi.jobResultGetCircuitCount(handle);
        for (long index = 0; index < circuitCount; index++) {
            try (AlqCounts handleOfCounts = AlqApi.jobResultGetCounts(handle, index)) {
                counts.add(Counts.read(handleOfCounts));
            }
        }
    }

    /** How many times each circuit was run. */
    public long shots() {
        return shots;
    }

    /** The counts of the first circuit: see {@link #getCounts(int)}. */
    public SortedMap<String, Long> getCounts() {
        return getCounts(0);
    }

    /**
     * Gives how many shots measured each value of the bits of the circuit at an index, from 0, in the order of
     * the values. A key has a character a bit, the first bit last. The map cannot be changed.
     */
    public SortedMap<String, Long> getCounts(int circuit) {
        return counts.get(circuit);
    }
}
