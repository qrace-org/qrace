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
 * What a transmon's drive line plays that also reaches another transmon.
 * @param line The transmon whose drive line it is.
 * @param transmon The transmon it also reaches.
 * @param gain Its amplitude at that transmon, against the line's at its own.
 * @param phase How far its carrier is ahead there of the line's at its own, in degrees.
 */
public record RfqTwinCrosstalk(String line, String transmon, double gain, double phase) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        ADDRESS,
        JAVA_DOUBLE,
        JAVA_DOUBLE);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.line));
        memory.set(ADDRESS, offset + 8, Memory.text(arena, this.transmon));
        memory.set(JAVA_DOUBLE, offset + 16, this.gain);
        memory.set(JAVA_DOUBLE, offset + 24, this.phase);
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTwinCrosstalk read(MemorySegment memory, long offset) {
        String lineNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        String transmonNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
        double gainNativeRead = memory.get(JAVA_DOUBLE, offset + 16);
        double phaseNativeRead = memory.get(JAVA_DOUBLE, offset + 24);
        return new RfqTwinCrosstalk(lineNativeRead, transmonNativeRead, gainNativeRead, phaseNativeRead);
    }
}
