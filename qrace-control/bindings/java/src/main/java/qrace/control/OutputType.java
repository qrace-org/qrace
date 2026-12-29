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

package qrace.control;

/** The type an {@code output} of a program is declared with. */
public enum OutputType {
    /** A truth value. */
    BOOL,

    /** A whole number with a sign. */
    INT,

    /** A whole number without a sign. */
    UINT,

    /** A number with a fraction. */
    FLOAT,

    /** An angle, in radians. */
    ANGLE,

    /** A bit, or a register of them. */
    BIT
}
