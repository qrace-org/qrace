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
 * A gate that is no more than its qubits, for `rfq_operation_gate`.
 */
public enum RfqGate {
    /**
     * On one qubit, as each up to `RFQ_GATE_T_DAGGER`.
     */
    X(1),
    Y(2),
    X90(3),
    Y90(4),
    Z(5),
    Z90(6),
    S(7),
    S_DAGGER(8),
    T(9),
    T_DAGGER(10),
    /**
     * On one qubit or more, as `RFQ_GATE_RESET`.
     */
    H(11),
    /**
     * Waits for the qubits to relax.
     */
    RESET(12),
    /**
     * On a control and a target qubit, in that order, as `RFQ_GATE_CNOT`.
     */
    CZ(13),
    CNOT(14);

    /** The number C has for it. */
    public final int value;

    RfqGate(int value) {
        this.value = value;
    }

    /** The variant C has a number for. */
    public static RfqGate of(int value) {
        for (RfqGate variant : values()) {
            if (variant.value == value) {
                return variant;
            }
        }
        throw new IllegalArgumentException("RfqGate has no variant " + value);
    }
}
