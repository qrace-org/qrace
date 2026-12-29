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
 * One key and its count: a value of the bits and how many shots measured it, or the name of
 * an operation and how many of it a circuit has.
 * @param key A value of the bits is written as Qiskit writes it: a character a bit, the first bit of a register last, and the registers apart by a space, the first register last. Zero-terminated text the counts own, valid until the counts are freed.
 */
public record QraceCount(String key, long count) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_LONG);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static QraceCount read(MemorySegment memory, long offset) {
        String keyNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        long countNativeRead = memory.get(JAVA_LONG, offset + 8);
        return new QraceCount(keyNativeRead, countNativeRead);
    }
}
