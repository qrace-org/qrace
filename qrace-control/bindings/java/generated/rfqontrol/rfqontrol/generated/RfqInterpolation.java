// This code is part of rfqontrol.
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
//
// Generated from the abi.json of rfqontrol by rfqontrol-bindgen. Do not edit.

package rfqontrol.generated;

import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_BOOLEAN;
import static java.lang.foreign.ValueLayout.JAVA_BYTE;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;
import static java.lang.foreign.ValueLayout.JAVA_SHORT;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;

/**
 * How a numerical pulse's samples become samples on the instrument's time grid. 0 is
 * `RFQ_INTERPOLATION_LINEAR`.
 */
public enum RfqInterpolation {
    LINEAR(1),
    NEAREST(2),
    ZERO(3),
    SLINEAR(4),
    QUADRATIC(5),
    CUBIC(6);

    /** The number C has for it. */
    public final int value;

    RfqInterpolation(int value) {
        this.value = value;
    }

    /** The variant C has a number for. */
    public static RfqInterpolation of(int value) {
        for (RfqInterpolation variant : values()) {
            if (variant.value == value) {
                return variant;
            }
        }
        throw new IllegalArgumentException("RfqInterpolation has no variant " + value);
    }
}
