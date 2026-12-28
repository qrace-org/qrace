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
 * How circuits are run on a backend: {@code new RunOptions().withShots(100)}. What is null is left to the library.
 *
 * @param shots How many times each circuit is run: 1024 if left out.
 */
public record RunOptions(Long shots) {
    /** Leaves every option out. */
    public RunOptions() {
        this(null);
    }

    /** The same options with another {@link #shots}. */
    public RunOptions withShots(long shots) {
        return new RunOptions(shots);
    }
}
