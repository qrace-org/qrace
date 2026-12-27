// This code is part of rfqontrol-tuner.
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
// Generated from the abi.json of rfqontrol_tuner by rfqontrol-bindgen. Do not edit.

package rfqontrol.tuner.generated;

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
 * What a function did: `RFQ_TUNER_OK`, or why it failed, which `rfq_tuner_last_error_message` says.
 */
public enum RfqTunerStatus {
    OK(0),
    /**
     * An instrument could not be reached, or the connection broke.
     */
    CONNECTION_ERROR(1),
    /**
     * An instrument did not answer in time.
     */
    TIMEOUT(2),
    /**
     * An instrument answered with something its protocol does not allow.
     */
    PROTOCOL_ERROR(3),
    /**
     * An instrument reported an error of its own.
     */
    INSTRUMENT_ERROR(4),
    /**
     * An instrument, or something asked of it, is not supported.
     */
    UNSUPPORTED(5),
    /**
     * The caller passed a value that cannot be used.
     */
    INVALID_INPUT(6),
    /**
     * A fault in rfqontrol-tuner itself.
     */
    INTERNAL_ERROR(7),
    /**
     * The caller stopped what was being done before it was done.
     */
    STOPPED(8),
    /**
     * A file could not be read or written.
     */
    IO_ERROR(9),
    /**
     * An analysis could not find what it looks for.
     */
    ANALYSIS_FAILED(10);

    /** The number C has for it. */
    public final int value;

    RfqTunerStatus(int value) {
        this.value = value;
    }

    /** The variant C has a number for. */
    public static RfqTunerStatus of(int value) {
        for (RfqTunerStatus variant : values()) {
            if (variant.value == value) {
                return variant;
            }
        }
        throw new IllegalArgumentException("RfqTunerStatus has no variant " + value);
    }
}
