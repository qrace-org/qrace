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
 * How counts are drawn: {@code new HistogramOptions().withScale(2)}. What is null is left to the library.
 *
 * @param scale How many times its own size the chart is shown at: 1 if left out.
 * @param theme The page it is made for: a light one if left out.
 */
public record HistogramOptions(Double scale, Theme theme) {
    /** Leaves every option out. */
    public HistogramOptions() {
        this(null, null);
    }

    /** The same options with another {@link #scale}. */
    public HistogramOptions withScale(double scale) {
        return new HistogramOptions(scale, theme);
    }

    /** The same options with another {@link #theme}. */
    public HistogramOptions withTheme(Theme theme) {
        return new HistogramOptions(scale, theme);
    }
}
