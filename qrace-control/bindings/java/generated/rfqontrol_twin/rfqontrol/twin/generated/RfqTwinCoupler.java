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
 * A flux-tunable coupler, by its name. A number that may be left out is null if it is.
 * @param transmons The names of the transmons it couples.
 * @param maxFrequency Of its transition from |0&gt; to |1&gt; at zero flux, in Hz.
 * @param asymmetry The part of its Josephson energy left at half a flux quantum, from 0 to 1.
 * @param anharmonicity In Hz; below 0.
 * @param couplings Its exchange coupling to each of its transmons, in their order, in Hz.
 * @param directCoupling The exchange coupling between its transmons themselves, in Hz.
 * @param t1 Its relaxation time, in seconds; null if it does not decay.
 * @param t2 Its dephasing time, in seconds; given with `t1`.
 * @param fluxOffset Its flux, in flux quanta, without a current or a pulse.
 * @param fluxPerCurrent The flux, in flux quanta, of an ampere of DC current.
 * @param fluxPerAmplitude The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip; not 0.
 */
public record RfqTwinCoupler(String name, String[] transmons, double maxFrequency, double asymmetry, double anharmonicity, double[] couplings, double directCoupling, Double t1, Double t2, double fluxOffset, double fluxPerCurrent, double fluxPerAmplitude) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        MemoryLayout.sequenceLayout(2, ADDRESS),
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        MemoryLayout.sequenceLayout(2, JAVA_DOUBLE),
        JAVA_DOUBLE,
        ADDRESS,
        ADDRESS,
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        JAVA_DOUBLE);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
        Memory.checkSize("transmons", this.transmons.length, 2, true);
        for (int i = 0; i < this.transmons.length; i++) {
            memory.set(ADDRESS, offset + 8 + i * 8L, Memory.text(arena, this.transmons[i]));
        }
        memory.set(JAVA_DOUBLE, offset + 24, this.maxFrequency);
        memory.set(JAVA_DOUBLE, offset + 32, this.asymmetry);
        memory.set(JAVA_DOUBLE, offset + 40, this.anharmonicity);
        Memory.checkSize("couplings", this.couplings.length, 2, true);
        for (int i = 0; i < this.couplings.length; i++) {
            memory.set(JAVA_DOUBLE, offset + 48 + i * 8L, this.couplings[i]);
        }
        memory.set(JAVA_DOUBLE, offset + 64, this.directCoupling);
        MemorySegment t1Native = MemorySegment.NULL;
        if (this.t1 != null) {
            t1Native = arena.allocate(8L, 8L);
            t1Native.set(JAVA_DOUBLE, 0, this.t1);
        }
        memory.set(ADDRESS, offset + 72, t1Native);
        MemorySegment t2Native = MemorySegment.NULL;
        if (this.t2 != null) {
            t2Native = arena.allocate(8L, 8L);
            t2Native.set(JAVA_DOUBLE, 0, this.t2);
        }
        memory.set(ADDRESS, offset + 80, t2Native);
        memory.set(JAVA_DOUBLE, offset + 88, this.fluxOffset);
        memory.set(JAVA_DOUBLE, offset + 96, this.fluxPerCurrent);
        memory.set(JAVA_DOUBLE, offset + 104, this.fluxPerAmplitude);
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTwinCoupler read(MemorySegment memory, long offset) {
        String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        String[] transmonsNativeRead = new String[2];
        for (int i = 0; i < transmonsNativeRead.length; i++) {
            transmonsNativeRead[i] = Memory.readText(memory.get(ADDRESS, offset + 8 + i * 8L));
        }
        double maxFrequencyNativeRead = memory.get(JAVA_DOUBLE, offset + 24);
        double asymmetryNativeRead = memory.get(JAVA_DOUBLE, offset + 32);
        double anharmonicityNativeRead = memory.get(JAVA_DOUBLE, offset + 40);
        double[] couplingsNativeRead = new double[2];
        for (int i = 0; i < couplingsNativeRead.length; i++) {
            couplingsNativeRead[i] = memory.get(JAVA_DOUBLE, offset + 48 + i * 8L);
        }
        double directCouplingNativeRead = memory.get(JAVA_DOUBLE, offset + 64);
        MemorySegment t1NativeReadPointer = memory.get(ADDRESS, offset + 72);
        Double t1NativeRead = Memory.isNull(t1NativeReadPointer) ? null : Memory.view(t1NativeReadPointer, 8L).get(JAVA_DOUBLE, 0);
        MemorySegment t2NativeReadPointer = memory.get(ADDRESS, offset + 80);
        Double t2NativeRead = Memory.isNull(t2NativeReadPointer) ? null : Memory.view(t2NativeReadPointer, 8L).get(JAVA_DOUBLE, 0);
        double fluxOffsetNativeRead = memory.get(JAVA_DOUBLE, offset + 88);
        double fluxPerCurrentNativeRead = memory.get(JAVA_DOUBLE, offset + 96);
        double fluxPerAmplitudeNativeRead = memory.get(JAVA_DOUBLE, offset + 104);
        return new RfqTwinCoupler(nameNativeRead, transmonsNativeRead, maxFrequencyNativeRead, asymmetryNativeRead, anharmonicityNativeRead, couplingsNativeRead, directCouplingNativeRead, t1NativeRead, t2NativeRead, fluxOffsetNativeRead, fluxPerCurrentNativeRead, fluxPerAmplitudeNativeRead);
    }
}
