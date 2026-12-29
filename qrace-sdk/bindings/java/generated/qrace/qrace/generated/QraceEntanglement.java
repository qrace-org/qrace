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
//
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

package qrace.generated;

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
 * Which qubits a layer of an ansatz ties together, each pair with a `cx`.
 */
public enum QraceEntanglement {
    /**
     * Each qubit with the next, the last pair first. It gives the same as
     * `QRACE_ENTANGLEMENT_FULL`, with fewer gates.
     */
    REVERSE_LINEAR(0),
    /**
     * Each qubit with the next, the first pair first.
     */
    LINEAR(1),
    /**
     * The last qubit with the first, and then as `QRACE_ENTANGLEMENT_LINEAR`.
     */
    CIRCULAR(2),
    /**
     * Each qubit with every one after it.
     */
    FULL(3);

    /** The number C has for it. */
    public final int value;

    QraceEntanglement(int value) {
        this.value = value;
    }

    /** The variant C has a number for. */
    public static QraceEntanglement of(int value) {
        for (QraceEntanglement variant : values()) {
            if (variant.value == value) {
                return variant;
            }
        }
        throw new IllegalArgumentException("QraceEntanglement has no variant " + value);
    }
}
