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
 * A waveform or a weight of a sequence, by name.
 * @param name Zero-terminated.
 * @param data The samples, each between -1 and 1; null if `length` is 0.
 * @param index The number the program refers to it by, or null for the cluster to pick one.
 */
public record RfqWaveform(String name, double[] data, Long index) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        ADDRESS,
        JAVA_LONG,
        ADDRESS);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
        MemorySegment dataNative = Memory.allocate(arena, 8L, 8L, this.data.length);
        for (int i = 0; i < this.data.length; i++) {
            dataNative.set(JAVA_DOUBLE, i * 8L, this.data[i]);
        }
        memory.set(ADDRESS, offset + 8, dataNative);
        memory.set(JAVA_LONG, offset + 16, Memory.length("length", data.length));
        MemorySegment indexNative = MemorySegment.NULL;
        if (this.index != null) {
            indexNative = arena.allocate(4L, 4L);
            indexNative.set(JAVA_INT, 0, Memory.toU32(this.index));
        }
        memory.set(ADDRESS, offset + 24, indexNative);
    }
}
