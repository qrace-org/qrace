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
 * How a circuit is drawn as LaTeX: {@code new LatexOptions().withFold(20)}. What is null is left to the library.
 *
 * @param fold The most columns of the circuit a row has, or -1 for one row: 25 if left out.
 */
public record LatexOptions(Integer fold) {
    /** Leaves every option out. */
    public LatexOptions() {
        this(null);
    }

    /** The same options with another {@link #fold}. */
    public LatexOptions withFold(int fold) {
        return new LatexOptions(fold);
    }
}
