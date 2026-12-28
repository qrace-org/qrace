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
 * How a circuit is drawn as SVG: {@code new SvgOptions().withScale(2)}. What is null is left to the library.
 *
 * @param fold The most columns of the circuit a row has, or -1 for one row: 25 if left out.
 * @param scale How many times its own size the drawing is shown at: 1 if left out.
 * @param theme The page it is made for: a light one if left out.
 */
public record SvgOptions(Integer fold, Double scale, Theme theme) {
    /** Leaves every option out. */
    public SvgOptions() {
        this(null, null, null);
    }

    /** The same options with another {@link #fold}. */
    public SvgOptions withFold(int fold) {
        return new SvgOptions(fold, scale, theme);
    }

    /** The same options with another {@link #scale}. */
    public SvgOptions withScale(double scale) {
        return new SvgOptions(fold, scale, theme);
    }

    /** The same options with another {@link #theme}. */
    public SvgOptions withTheme(Theme theme) {
        return new SvgOptions(fold, scale, theme);
    }
}
