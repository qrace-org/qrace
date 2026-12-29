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

import qrace.generated.QraceTheme;

/** The page an SVG drawing is made for. */
public enum Theme {
    /** Dark lines on white. */
    LIGHT(QraceTheme.LIGHT),

    /** Light lines on near black. */
    DARK(QraceTheme.DARK);

    /** What the library calls it. */
    final QraceTheme nativeTheme;

    Theme(QraceTheme nativeTheme) {
        this.nativeTheme = nativeTheme;
    }
}
