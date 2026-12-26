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
 * A coupler's flux line.
 * @param mixerFrequency The frequency of the local oscillator that mixes an RF output down, in Hz; null for a baseband output.
 */
public record RfqTwinFluxLine(String coupler, RfqTwinConnector port, Double mixerFrequency) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        RfqTwinConnector.LAYOUT,
        ADDRESS);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.coupler));
        this.port.write(memory, offset + 8, arena);
        MemorySegment mixerFrequencyNative = MemorySegment.NULL;
        if (this.mixerFrequency != null) {
            mixerFrequencyNative = arena.allocate(8L, 8L);
            mixerFrequencyNative.set(JAVA_DOUBLE, 0, this.mixerFrequency);
        }
        memory.set(ADDRESS, offset + 32, mixerFrequencyNative);
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTwinFluxLine read(MemorySegment memory, long offset) {
        String couplerNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        RfqTwinConnector portNativeRead = RfqTwinConnector.read(memory, offset + 8);
        MemorySegment mixerFrequencyNativeReadPointer = memory.get(ADDRESS, offset + 32);
        Double mixerFrequencyNativeRead = Memory.isNull(mixerFrequencyNativeReadPointer) ? null : Memory.view(mixerFrequencyNativeReadPointer, 8L).get(JAVA_DOUBLE, 0);
        return new RfqTwinFluxLine(couplerNativeRead, portNativeRead, mixerFrequencyNativeRead);
    }
}
