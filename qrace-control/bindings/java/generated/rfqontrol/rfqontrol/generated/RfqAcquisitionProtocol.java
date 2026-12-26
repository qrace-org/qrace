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
 * How an acquisition was made.
 */
public enum RfqAcquisitionProtocol {
    SSB_INTEGRATION_COMPLEX(0),
    NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION(1),
    THRESHOLDED_IQ_INTEGRATION(2),
    TRACE(3),
    TRIGGER_COUNT(4),
    THRESHOLDED_TRIGGER_COUNT(5),
    TIMETAG(6),
    TIMETAG_TRACE(7);

    /** The number C has for it. */
    public final int value;

    RfqAcquisitionProtocol(int value) {
        this.value = value;
    }

    /** The variant C has a number for. */
    public static RfqAcquisitionProtocol of(int value) {
        for (RfqAcquisitionProtocol variant : values()) {
            if (variant.value == value) {
                return variant;
            }
        }
        throw new IllegalArgumentException("RfqAcquisitionProtocol has no variant " + value);
    }
}
