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
 * A complex number: a real and an imaginary part.
 */
public record QraceComplex(double re, double im) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        JAVA_DOUBLE,
        JAVA_DOUBLE);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(JAVA_DOUBLE, offset + 0, this.re);
        memory.set(JAVA_DOUBLE, offset + 8, this.im);
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static QraceComplex read(MemorySegment memory, long offset) {
        double reNativeRead = memory.get(JAVA_DOUBLE, offset + 0);
        double imNativeRead = memory.get(JAVA_DOUBLE, offset + 8);
        return new QraceComplex(reNativeRead, imNativeRead);
    }
}
