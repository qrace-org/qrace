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

/** A point of an operation that another is placed against. */
public enum ReferencePoint {
    /** When it starts. */
    START,

    /** Halfway through it. */
    CENTER,

    /** When it ends. */
    END;

    /** The number the C ABI has for a point, or 0, which is its default, for none. */
    static long toLayer(ReferencePoint point) {
        return point == null ? 0 : point.ordinal() + 1;
    }
}
