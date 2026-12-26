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
 * A readout feedline: the resonators hanging on it, and where it meets the cluster.
 * @param transmons The names of the `transmon_count` transmons whose resonators hang on it.
 * @param source The output that drives it.
 * @param sink The input it reaches.
 * @param noise The standard deviation of the I, and of the Q, averaged over a microsecond, in full-scale units.
 * @param delay The time of flight from its output to its input, in ns.
 */
public record RfqTwinFeedline(String[] transmons, RfqTwinConnector source, RfqTwinConnector sink, double noise, long delay) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_LONG,
        RfqTwinConnector.LAYOUT,
        RfqTwinConnector.LAYOUT,
        JAVA_DOUBLE,
        JAVA_LONG);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        MemorySegment transmonsNative = Memory.allocate(arena, 8L, 8L, this.transmons.length);
        for (int i = 0; i < this.transmons.length; i++) {
            transmonsNative.set(ADDRESS, i * 8L, Memory.text(arena, this.transmons[i]));
        }
        memory.set(ADDRESS, offset + 0, transmonsNative);
        memory.set(JAVA_LONG, offset + 8, Memory.length("transmon_count", transmons.length));
        this.source.write(memory, offset + 16, arena);
        this.sink.write(memory, offset + 40, arena);
        memory.set(JAVA_DOUBLE, offset + 64, this.noise);
        memory.set(JAVA_LONG, offset + 72, this.delay);
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTwinFeedline read(MemorySegment memory, long offset) {
        String[] transmonsNativeRead = new String[Memory.count(memory.get(ADDRESS, offset + 0), memory.get(JAVA_LONG, offset + 8))];
        MemorySegment transmonsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 0), transmonsNativeRead.length * 8L);
        for (int i = 0; i < transmonsNativeRead.length; i++) {
            transmonsNativeRead[i] = Memory.readText(transmonsNativeReadView.get(ADDRESS, i * 8L));
        }
        RfqTwinConnector sourceNativeRead = RfqTwinConnector.read(memory, offset + 16);
        RfqTwinConnector sinkNativeRead = RfqTwinConnector.read(memory, offset + 40);
        double noiseNativeRead = memory.get(JAVA_DOUBLE, offset + 64);
        long delayNativeRead = memory.get(JAVA_LONG, offset + 72);
        return new RfqTwinFeedline(transmonsNativeRead, sourceNativeRead, sinkNativeRead, noiseNativeRead, delayNativeRead);
    }
}
