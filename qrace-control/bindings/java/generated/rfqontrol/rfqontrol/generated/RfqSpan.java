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
 * The range of a DAC. Its 18 bits are spread over the span, so a narrower span has finer
 * steps.
 */
public enum RfqSpan {
    /**
     * 0 to 50 mA, on an S4g.
     */
    SPAN_MAX_UNI(0),
    /**
     * -50 to 50 mA, on an S4g.
     */
    SPAN_MAX_BI(1),
    /**
     * -25 to 25 mA, on an S4g.
     */
    SPAN_MIN_BI(2),
    /**
     * 0 to 4 V, on a D5a.
     */
    SPAN_4V_UNI(3),
    /**
     * -4 to 4 V, on a D5a.
     */
    SPAN_4V_BI(4),
    /**
     * 0 to 8 V, on a D5a.
     */
    SPAN_8V_UNI(5),
    /**
     * -8 to 8 V, on a D5a.
     */
    SPAN_8V_BI(6),
    /**
     * -2 to 2 V, on a D5a.
     */
    SPAN_2V_BI(7);

    /** The number C has for it. */
    public final int value;

    RfqSpan(int value) {
        this.value = value;
    }

    /** The variant C has a number for. */
    public static RfqSpan of(int value) {
        for (RfqSpan variant : values()) {
            if (variant.value == value) {
                return variant;
            }
        }
        throw new IllegalArgumentException("RfqSpan has no variant " + value);
    }
}
