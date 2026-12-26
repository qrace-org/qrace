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
// Generated from the abi.json of rfqontrol_twin by rfqontrol-bindgen. Do not edit.

package rfqontrol.twin.generated;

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
 * What a call came to. Anything but `RFQ_TWIN_OK` is a failure.
 */
public enum RfqTwinStatus {
    OK(0),
    /**
     * The caller passed a value that cannot be used: a chip, a wiring or an option the twin
     * refuses, or a null pointer.
     */
    INVALID_INPUT(1),
    /**
     * An instrument of the twin could not listen on a port.
     */
    LISTEN_ERROR(2),
    /**
     * A fault in the twin itself.
     */
    INTERNAL_ERROR(3);

    /** The number C has for it. */
    public final int value;

    RfqTwinStatus(int value) {
        this.value = value;
    }

    /** The variant C has a number for. */
    public static RfqTwinStatus of(int value) {
        for (RfqTwinStatus variant : values()) {
            if (variant.value == value) {
                return variant;
            }
        }
        throw new IllegalArgumentException("RfqTwinStatus has no variant " + value);
    }
}
