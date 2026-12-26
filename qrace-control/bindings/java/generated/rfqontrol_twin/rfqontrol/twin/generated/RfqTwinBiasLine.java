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
 * A coupler's DC bias: an output of a module of an SPI rack.
 * @param component The name of the rack.
 * @param module The module's address in the rack, from 1 to 15.
 * @param dac The output's index on the module.
 * @param resistance The resistance, in ohms, that turns the voltage of a D5a into a current; null on an S4g.
 */
public record RfqTwinBiasLine(String coupler, String component, int module, int dac, Double resistance) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        ADDRESS,
        JAVA_BYTE,
        JAVA_BYTE,
        MemoryLayout.paddingLayout(6),
        ADDRESS);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.coupler));
        memory.set(ADDRESS, offset + 8, Memory.text(arena, this.component));
        memory.set(JAVA_BYTE, offset + 16, Memory.toU8(this.module));
        memory.set(JAVA_BYTE, offset + 17, Memory.toU8(this.dac));
        MemorySegment resistanceNative = MemorySegment.NULL;
        if (this.resistance != null) {
            resistanceNative = arena.allocate(8L, 8L);
            resistanceNative.set(JAVA_DOUBLE, 0, this.resistance);
        }
        memory.set(ADDRESS, offset + 24, resistanceNative);
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTwinBiasLine read(MemorySegment memory, long offset) {
        String couplerNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        String componentNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
        int moduleNativeRead = Byte.toUnsignedInt(memory.get(JAVA_BYTE, offset + 16));
        int dacNativeRead = Byte.toUnsignedInt(memory.get(JAVA_BYTE, offset + 17));
        MemorySegment resistanceNativeReadPointer = memory.get(ADDRESS, offset + 24);
        Double resistanceNativeRead = Memory.isNull(resistanceNativeReadPointer) ? null : Memory.view(resistanceNativeReadPointer, 8L).get(JAVA_DOUBLE, 0);
        return new RfqTwinBiasLine(couplerNativeRead, componentNativeRead, moduleNativeRead, dacNativeRead, resistanceNativeRead);
    }
}
