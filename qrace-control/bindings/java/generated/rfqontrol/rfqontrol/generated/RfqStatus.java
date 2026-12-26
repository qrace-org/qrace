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
 * What a call came to. Anything but `RFQ_OK` is a failure.
 */
public enum RfqStatus {
    OK(0),
    /**
     * The instrument could not be reached, or the connection broke.
     */
    CONNECTION_ERROR(1),
    /**
     * The instrument did not answer in time.
     */
    TIMEOUT(2),
    /**
     * The instrument answered with something its protocol does not allow.
     */
    PROTOCOL_ERROR(3),
    /**
     * The instrument reported an error of its own.
     */
    INSTRUMENT_ERROR(4),
    /**
     * The instrument, or something asked of it, is not supported.
     */
    UNSUPPORTED(5),
    /**
     * The caller passed a value that cannot be used.
     */
    INVALID_INPUT(6),
    /**
     * A fault in rfqontrol itself.
     */
    INTERNAL_ERROR(7),
    /**
     * The caller stopped what was being done before it was done.
     */
    STOPPED(8);

    /** The number C has for it. */
    public final int value;

    RfqStatus(int value) {
        this.value = value;
    }

    /** The variant C has a number for. */
    public static RfqStatus of(int value) {
        for (RfqStatus variant : values()) {
            if (variant.value == value) {
                return variant;
            }
        }
        throw new IllegalArgumentException("RfqStatus has no variant " + value);
    }
}
