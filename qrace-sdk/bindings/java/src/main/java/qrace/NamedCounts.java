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

import java.util.Map;
import java.util.Objects;

/**
 * What a run counted, and the name the run has in a chart.
 *
 * @param name The name of the run.
 * @param counts How many shots had each key.
 */
public record NamedCounts(String name, Map<String, Long> counts) {
    /** Takes neither as null. */
    public NamedCounts {
        Objects.requireNonNull(name, "name");
        Objects.requireNonNull(counts, "counts");
    }
}
