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
 * The outputs, or the inputs, a sequencer's paths are connected to: those of path 0 (I) and
 * those of path 1 (Q). A list of none may be null, with a length of 0.
 */
public record RfqChannelMap(long[] path0, long[] path1) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        JAVA_LONG);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        MemorySegment path0Native = Memory.allocate(arena, 4L, 4L, this.path0.length);
        for (int i = 0; i < this.path0.length; i++) {
            path0Native.set(JAVA_INT, i * 4L, Memory.toU32(this.path0[i]));
        }
        memory.set(ADDRESS, offset + 0, path0Native);
        memory.set(JAVA_LONG, offset + 8, Memory.length("path0_length", path0.length));
        MemorySegment path1Native = Memory.allocate(arena, 4L, 4L, this.path1.length);
        for (int i = 0; i < this.path1.length; i++) {
            path1Native.set(JAVA_INT, i * 4L, Memory.toU32(this.path1[i]));
        }
        memory.set(ADDRESS, offset + 16, path1Native);
        memory.set(JAVA_LONG, offset + 24, Memory.length("path1_length", path1.length));
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqChannelMap read(MemorySegment memory, long offset) {
        long[] path0NativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 0), memory.get(JAVA_LONG, offset + 8))];
        MemorySegment path0NativeReadView = Memory.view(memory.get(ADDRESS, offset + 0), path0NativeRead.length * 4L);
        for (int i = 0; i < path0NativeRead.length; i++) {
            path0NativeRead[i] = Integer.toUnsignedLong(path0NativeReadView.get(JAVA_INT, i * 4L));
        }
        long[] path1NativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 16), memory.get(JAVA_LONG, offset + 24))];
        MemorySegment path1NativeReadView = Memory.view(memory.get(ADDRESS, offset + 16), path1NativeRead.length * 4L);
        for (int i = 0; i < path1NativeRead.length; i++) {
            path1NativeRead[i] = Integer.toUnsignedLong(path1NativeReadView.get(JAVA_INT, i * 4L));
        }
        return new RfqChannelMap(path0NativeRead, path1NativeRead);
    }
}
