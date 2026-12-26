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
 * An RF output or input of a module of a cluster, and the gain of the cable on it.
 * @param component The name of the cluster.
 * @param slot The module's slot, from 1.
 * @param gain In dB, attenuators and amplifiers together.
 */
public record RfqTwinConnector(String component, long slot, long index, double gain) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_INT,
        JAVA_INT,
        JAVA_DOUBLE);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.component));
        memory.set(JAVA_INT, offset + 8, Memory.toU32(this.slot));
        memory.set(JAVA_INT, offset + 12, Memory.toU32(this.index));
        memory.set(JAVA_DOUBLE, offset + 16, this.gain);
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTwinConnector read(MemorySegment memory, long offset) {
        String componentNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        long slotNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 8));
        long indexNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 12));
        double gainNativeRead = memory.get(JAVA_DOUBLE, offset + 16);
        return new RfqTwinConnector(componentNativeRead, slotNativeRead, indexNativeRead, gainNativeRead);
    }
}
