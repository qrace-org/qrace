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
 * A chip: each array holds its count of values, and is null if that is 0. A number that may be
 * left out is null if it is.
 * @param staticZz Whether two driven transmons pick up the static ZZ of the parked coupler between them; true if null.
 * @param noiseSeed What seeds the noise; fresh for each twin if null.
 * @param fluxPhaseBins How many bins a turn of a flux pulse's carrier phase is rounded to; exact if null.
 */
public record RfqTwinChipValues(RfqTwinTransmon[] transmons, RfqTwinResonator[] resonators, RfqTwinCoupler[] couplers, Boolean staticZz, Long noiseSeed, Long fluxPhaseBins) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        ADDRESS,
        ADDRESS);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        MemorySegment transmonsNative = Memory.allocate(arena, RfqTwinTransmon.SIZE, RfqTwinTransmon.ALIGNMENT, this.transmons.length);
        for (int i = 0; i < this.transmons.length; i++) {
            this.transmons[i].write(transmonsNative, i * RfqTwinTransmon.SIZE, arena);
        }
        memory.set(ADDRESS, offset + 0, transmonsNative);
        memory.set(JAVA_LONG, offset + 8, Memory.length("transmon_count", transmons.length));
        MemorySegment resonatorsNative = Memory.allocate(arena, RfqTwinResonator.SIZE, RfqTwinResonator.ALIGNMENT, this.resonators.length);
        for (int i = 0; i < this.resonators.length; i++) {
            this.resonators[i].write(resonatorsNative, i * RfqTwinResonator.SIZE, arena);
        }
        memory.set(ADDRESS, offset + 16, resonatorsNative);
        memory.set(JAVA_LONG, offset + 24, Memory.length("resonator_count", resonators.length));
        MemorySegment couplersNative = Memory.allocate(arena, RfqTwinCoupler.SIZE, RfqTwinCoupler.ALIGNMENT, this.couplers.length);
        for (int i = 0; i < this.couplers.length; i++) {
            this.couplers[i].write(couplersNative, i * RfqTwinCoupler.SIZE, arena);
        }
        memory.set(ADDRESS, offset + 32, couplersNative);
        memory.set(JAVA_LONG, offset + 40, Memory.length("coupler_count", couplers.length));
        MemorySegment staticZzNative = MemorySegment.NULL;
        if (this.staticZz != null) {
            staticZzNative = arena.allocate(1L, 1L);
            staticZzNative.set(JAVA_BOOLEAN, 0, this.staticZz);
        }
        memory.set(ADDRESS, offset + 48, staticZzNative);
        MemorySegment noiseSeedNative = MemorySegment.NULL;
        if (this.noiseSeed != null) {
            noiseSeedNative = arena.allocate(8L, 8L);
            noiseSeedNative.set(JAVA_LONG, 0, this.noiseSeed);
        }
        memory.set(ADDRESS, offset + 56, noiseSeedNative);
        MemorySegment fluxPhaseBinsNative = MemorySegment.NULL;
        if (this.fluxPhaseBins != null) {
            fluxPhaseBinsNative = arena.allocate(4L, 4L);
            fluxPhaseBinsNative.set(JAVA_INT, 0, Memory.toU32(this.fluxPhaseBins));
        }
        memory.set(ADDRESS, offset + 64, fluxPhaseBinsNative);
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTwinChipValues read(MemorySegment memory, long offset) {
        RfqTwinTransmon[] transmonsNativeRead = new RfqTwinTransmon[Memory.count(memory.get(ADDRESS, offset + 0), memory.get(JAVA_LONG, offset + 8))];
        MemorySegment transmonsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 0), transmonsNativeRead.length * RfqTwinTransmon.SIZE);
        for (int i = 0; i < transmonsNativeRead.length; i++) {
            transmonsNativeRead[i] = RfqTwinTransmon.read(transmonsNativeReadView, i * RfqTwinTransmon.SIZE);
        }
        RfqTwinResonator[] resonatorsNativeRead = new RfqTwinResonator[Memory.count(memory.get(ADDRESS, offset + 16), memory.get(JAVA_LONG, offset + 24))];
        MemorySegment resonatorsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 16), resonatorsNativeRead.length * RfqTwinResonator.SIZE);
        for (int i = 0; i < resonatorsNativeRead.length; i++) {
            resonatorsNativeRead[i] = RfqTwinResonator.read(resonatorsNativeReadView, i * RfqTwinResonator.SIZE);
        }
        RfqTwinCoupler[] couplersNativeRead = new RfqTwinCoupler[Memory.count(memory.get(ADDRESS, offset + 32), memory.get(JAVA_LONG, offset + 40))];
        MemorySegment couplersNativeReadView = Memory.view(memory.get(ADDRESS, offset + 32), couplersNativeRead.length * RfqTwinCoupler.SIZE);
        for (int i = 0; i < couplersNativeRead.length; i++) {
            couplersNativeRead[i] = RfqTwinCoupler.read(couplersNativeReadView, i * RfqTwinCoupler.SIZE);
        }
        MemorySegment staticZzNativeReadPointer = memory.get(ADDRESS, offset + 48);
        Boolean staticZzNativeRead = Memory.isNull(staticZzNativeReadPointer) ? null : Memory.view(staticZzNativeReadPointer, 1L).get(JAVA_BOOLEAN, 0);
        MemorySegment noiseSeedNativeReadPointer = memory.get(ADDRESS, offset + 56);
        Long noiseSeedNativeRead = Memory.isNull(noiseSeedNativeReadPointer) ? null : Memory.view(noiseSeedNativeReadPointer, 8L).get(JAVA_LONG, 0);
        MemorySegment fluxPhaseBinsNativeReadPointer = memory.get(ADDRESS, offset + 64);
        Long fluxPhaseBinsNativeRead = Memory.isNull(fluxPhaseBinsNativeReadPointer) ? null : Integer.toUnsignedLong(Memory.view(fluxPhaseBinsNativeReadPointer, 4L).get(JAVA_INT, 0));
        return new RfqTwinChipValues(transmonsNativeRead, resonatorsNativeRead, couplersNativeRead, staticZzNativeRead, noiseSeedNativeRead, fluxPhaseBinsNativeRead);
    }
}
