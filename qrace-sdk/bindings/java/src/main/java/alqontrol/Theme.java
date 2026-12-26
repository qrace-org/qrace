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

import alqontrol.generated.AlqTheme;

/** The page an SVG drawing is made for. */
public enum Theme {
    /** Dark lines on white. */
    LIGHT(AlqTheme.LIGHT),

    /** Light lines on near black. */
    DARK(AlqTheme.DARK);

    /** What the library calls it. */
    final AlqTheme nativeTheme;

    Theme(AlqTheme nativeTheme) {
        this.nativeTheme = nativeTheme;
    }
}
