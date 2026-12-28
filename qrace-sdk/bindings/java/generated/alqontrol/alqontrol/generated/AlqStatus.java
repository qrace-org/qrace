// This code is part of alqontrol.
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
// Generated from the abi.json of alqontrol by rfqontrol-bindgen. Do not edit.

package alqontrol.generated;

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
 * What a call came to. Anything but `ALQ_OK` is a failure.
 *
 * The numbers are those of rfqontrol's `RfqStatus`, which has more of them: alqontrol has no
 * instrument to fail.
 */
public enum AlqStatus {
    OK(0),
    /**
     * A server could not be reached, or the connection broke.
     */
    CONNECTION_ERROR(1),
    /**
     * A server did not answer in time.
     */
    TIMEOUT(2),
    /**
     * A server or a quantum computer reported a failure of its own, such as a job that failed.
     */
    BACKEND_ERROR(4),
    /**
     * What is asked is not supported: a statement that is not simulated yet, or a circuit of
     * more qubits than fit in memory.
     */
    UNSUPPORTED(5),
    /**
     * The caller passed a value that cannot be used.
     */
    INVALID_INPUT(6),
    /**
     * A fault in alqontrol itself.
     */
    INTERNAL_ERROR(7);

    /** The number C has for it. */
    public final int value;

    AlqStatus(int value) {
        this.value = value;
    }

    /** The variant C has a number for. */
    public static AlqStatus of(int value) {
        for (AlqStatus variant : values()) {
            if (variant.value == value) {
                return variant;
            }
        }
        throw new IllegalArgumentException("AlqStatus has no variant " + value);
    }
}
