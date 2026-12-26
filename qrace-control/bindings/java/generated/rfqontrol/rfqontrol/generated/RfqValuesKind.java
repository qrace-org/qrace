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
 * Which arrays of an `RfqAcquisitionResult` hold its values.
 */
public enum RfqValuesKind {
    /**
     * Points in the IQ plane: `values` is I and `imaginary` is Q.
     */
    IQ(0),
    /**
     * 0 or 1 per value, or the fraction that were 1: `values`.
     */
    THRESHOLDED(1),
    /**
     * Counts of triggers: `values`.
     */
    COUNTS(2),
    /**
     * How many repetitions had each count of triggers: `counts` and `occurrences`.
     */
    DISTRIBUTION(3),
    /**
     * Times of time tags, in nanoseconds: `values`.
     */
    TIMES(4),
    /**
     * The times of the triggers of each window, in nanoseconds, one after the other in
     * `values`: window `k` ends before `trace_ends[k]`.
     */
    TIME_TRACES(5);

    /** The number C has for it. */
    public final int value;

    RfqValuesKind(int value) {
        this.value = value;
    }

    /** The variant C has a number for. */
    public static RfqValuesKind of(int value) {
        for (RfqValuesKind variant : values()) {
            if (variant.value == value) {
                return variant;
            }
        }
        throw new IllegalArgumentException("RfqValuesKind has no variant " + value);
    }
}
