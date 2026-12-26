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
 * A wiring: each array holds its count of values, and is null if that is 0.
 * @param synq The names of the clusters that SYNQ joins, which share their reference.
 */
public record RfqTwinWiringValues(RfqTwinDrive[] drives, RfqTwinFeedline[] feedlines, RfqTwinFluxLine[] fluxes, RfqTwinBiasLine[] biases, RfqTwinCrosstalk[] crosstalk, String[] synq) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        JAVA_LONG);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        MemorySegment drivesNative = Memory.allocate(arena, RfqTwinDrive.SIZE, RfqTwinDrive.ALIGNMENT, this.drives.length);
        for (int i = 0; i < this.drives.length; i++) {
            this.drives[i].write(drivesNative, i * RfqTwinDrive.SIZE, arena);
        }
        memory.set(ADDRESS, offset + 0, drivesNative);
        memory.set(JAVA_LONG, offset + 8, Memory.length("drive_count", drives.length));
        MemorySegment feedlinesNative = Memory.allocate(arena, RfqTwinFeedline.SIZE, RfqTwinFeedline.ALIGNMENT, this.feedlines.length);
        for (int i = 0; i < this.feedlines.length; i++) {
            this.feedlines[i].write(feedlinesNative, i * RfqTwinFeedline.SIZE, arena);
        }
        memory.set(ADDRESS, offset + 16, feedlinesNative);
        memory.set(JAVA_LONG, offset + 24, Memory.length("feedline_count", feedlines.length));
        MemorySegment fluxesNative = Memory.allocate(arena, RfqTwinFluxLine.SIZE, RfqTwinFluxLine.ALIGNMENT, this.fluxes.length);
        for (int i = 0; i < this.fluxes.length; i++) {
            this.fluxes[i].write(fluxesNative, i * RfqTwinFluxLine.SIZE, arena);
        }
        memory.set(ADDRESS, offset + 32, fluxesNative);
        memory.set(JAVA_LONG, offset + 40, Memory.length("flux_count", fluxes.length));
        MemorySegment biasesNative = Memory.allocate(arena, RfqTwinBiasLine.SIZE, RfqTwinBiasLine.ALIGNMENT, this.biases.length);
        for (int i = 0; i < this.biases.length; i++) {
            this.biases[i].write(biasesNative, i * RfqTwinBiasLine.SIZE, arena);
        }
        memory.set(ADDRESS, offset + 48, biasesNative);
        memory.set(JAVA_LONG, offset + 56, Memory.length("bias_count", biases.length));
        MemorySegment crosstalkNative = Memory.allocate(arena, RfqTwinCrosstalk.SIZE, RfqTwinCrosstalk.ALIGNMENT, this.crosstalk.length);
        for (int i = 0; i < this.crosstalk.length; i++) {
            this.crosstalk[i].write(crosstalkNative, i * RfqTwinCrosstalk.SIZE, arena);
        }
        memory.set(ADDRESS, offset + 64, crosstalkNative);
        memory.set(JAVA_LONG, offset + 72, Memory.length("crosstalk_count", crosstalk.length));
        MemorySegment synqNative = Memory.allocate(arena, 8L, 8L, this.synq.length);
        for (int i = 0; i < this.synq.length; i++) {
            synqNative.set(ADDRESS, i * 8L, Memory.text(arena, this.synq[i]));
        }
        memory.set(ADDRESS, offset + 80, synqNative);
        memory.set(JAVA_LONG, offset + 88, Memory.length("synq_count", synq.length));
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTwinWiringValues read(MemorySegment memory, long offset) {
        RfqTwinDrive[] drivesNativeRead = new RfqTwinDrive[Memory.count(memory.get(ADDRESS, offset + 0), memory.get(JAVA_LONG, offset + 8))];
        MemorySegment drivesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 0), drivesNativeRead.length * RfqTwinDrive.SIZE);
        for (int i = 0; i < drivesNativeRead.length; i++) {
            drivesNativeRead[i] = RfqTwinDrive.read(drivesNativeReadView, i * RfqTwinDrive.SIZE);
        }
        RfqTwinFeedline[] feedlinesNativeRead = new RfqTwinFeedline[Memory.count(memory.get(ADDRESS, offset + 16), memory.get(JAVA_LONG, offset + 24))];
        MemorySegment feedlinesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 16), feedlinesNativeRead.length * RfqTwinFeedline.SIZE);
        for (int i = 0; i < feedlinesNativeRead.length; i++) {
            feedlinesNativeRead[i] = RfqTwinFeedline.read(feedlinesNativeReadView, i * RfqTwinFeedline.SIZE);
        }
        RfqTwinFluxLine[] fluxesNativeRead = new RfqTwinFluxLine[Memory.count(memory.get(ADDRESS, offset + 32), memory.get(JAVA_LONG, offset + 40))];
        MemorySegment fluxesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 32), fluxesNativeRead.length * RfqTwinFluxLine.SIZE);
        for (int i = 0; i < fluxesNativeRead.length; i++) {
            fluxesNativeRead[i] = RfqTwinFluxLine.read(fluxesNativeReadView, i * RfqTwinFluxLine.SIZE);
        }
        RfqTwinBiasLine[] biasesNativeRead = new RfqTwinBiasLine[Memory.count(memory.get(ADDRESS, offset + 48), memory.get(JAVA_LONG, offset + 56))];
        MemorySegment biasesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 48), biasesNativeRead.length * RfqTwinBiasLine.SIZE);
        for (int i = 0; i < biasesNativeRead.length; i++) {
            biasesNativeRead[i] = RfqTwinBiasLine.read(biasesNativeReadView, i * RfqTwinBiasLine.SIZE);
        }
        RfqTwinCrosstalk[] crosstalkNativeRead = new RfqTwinCrosstalk[Memory.count(memory.get(ADDRESS, offset + 64), memory.get(JAVA_LONG, offset + 72))];
        MemorySegment crosstalkNativeReadView = Memory.view(memory.get(ADDRESS, offset + 64), crosstalkNativeRead.length * RfqTwinCrosstalk.SIZE);
        for (int i = 0; i < crosstalkNativeRead.length; i++) {
            crosstalkNativeRead[i] = RfqTwinCrosstalk.read(crosstalkNativeReadView, i * RfqTwinCrosstalk.SIZE);
        }
        String[] synqNativeRead = new String[Memory.count(memory.get(ADDRESS, offset + 80), memory.get(JAVA_LONG, offset + 88))];
        MemorySegment synqNativeReadView = Memory.view(memory.get(ADDRESS, offset + 80), synqNativeRead.length * 8L);
        for (int i = 0; i < synqNativeRead.length; i++) {
            synqNativeRead[i] = Memory.readText(synqNativeReadView.get(ADDRESS, i * 8L));
        }
        return new RfqTwinWiringValues(drivesNativeRead, feedlinesNativeRead, fluxesNativeRead, biasesNativeRead, crosstalkNativeRead, synqNativeRead);
    }
}
