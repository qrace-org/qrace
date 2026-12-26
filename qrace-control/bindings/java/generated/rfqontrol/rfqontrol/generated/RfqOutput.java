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
 * What one `output` is in each repetition. Its pointers are into an `RfqOutputs`, and valid
 * until that is freed.
 * @param name The name of the variable, zero-terminated.
 * @param width The width in bits an int or a uint is declared with; 0 if none.
 * @param shape None for one value; the size of a register of bits, or the dimensions of an array.
 * @param bools The values repetition by repetition, elements in the order of their indexes, the last changing first. One of these is set, by the type: `bools` for bool and bit, `integers` for int and uint, `floats` for float and angle. The others are null.
 */
public record RfqOutput(String name, RfqOutputType outputType, long width, long[] shape, boolean[] bools, long[] integers, double[] floats) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_INT,
        JAVA_INT,
        ADDRESS,
        JAVA_LONG,
        JAVA_LONG,
        ADDRESS,
        ADDRESS,
        ADDRESS);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqOutput read(MemorySegment memory, long offset) {
        String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        RfqOutputType outputTypeNativeRead = RfqOutputType.of(memory.get(JAVA_INT, offset + 8));
        long widthNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 12));
        long[] shapeNativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 16), memory.get(JAVA_LONG, offset + 24))];
        MemorySegment shapeNativeReadView = Memory.view(memory.get(ADDRESS, offset + 16), shapeNativeRead.length * 8L);
        for (int i = 0; i < shapeNativeRead.length; i++) {
            shapeNativeRead[i] = shapeNativeReadView.get(JAVA_LONG, i * 8L);
        }
        boolean[] boolsNativeRead = new boolean[Memory.count(memory.get(ADDRESS, offset + 40), memory.get(JAVA_LONG, offset + 32))];
        MemorySegment boolsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 40), boolsNativeRead.length * 1L);
        for (int i = 0; i < boolsNativeRead.length; i++) {
            boolsNativeRead[i] = boolsNativeReadView.get(JAVA_BOOLEAN, i * 1L);
        }
        long[] integersNativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 48), memory.get(JAVA_LONG, offset + 32))];
        MemorySegment integersNativeReadView = Memory.view(memory.get(ADDRESS, offset + 48), integersNativeRead.length * 8L);
        for (int i = 0; i < integersNativeRead.length; i++) {
            integersNativeRead[i] = integersNativeReadView.get(JAVA_LONG, i * 8L);
        }
        double[] floatsNativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 56), memory.get(JAVA_LONG, offset + 32))];
        MemorySegment floatsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 56), floatsNativeRead.length * 8L);
        for (int i = 0; i < floatsNativeRead.length; i++) {
            floatsNativeRead[i] = floatsNativeReadView.get(JAVA_DOUBLE, i * 8L);
        }
        return new RfqOutput(nameNativeRead, outputTypeNativeRead, widthNativeRead, shapeNativeRead, boolsNativeRead, integersNativeRead, floatsNativeRead);
    }
}
