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
 * A fixed-frequency transmon of a chip, by its name.
 * @param frequency Of the transition from |0&gt; to |1&gt;, in Hz.
 * @param anharmonicity The frequency of |1&gt; to |2&gt; less that of |0&gt; to |1&gt;, in Hz; below 0.
 * @param rabiFrequency The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip.
 * @param t1 The relaxation time, in seconds.
 * @param t2 The dephasing time, in seconds: at most twice `t1`.
 * @param residualPopulation The population of |1&gt; that it relaxes to, as its bath excites it, from 0 up to 0.5.
 * @param frequencyDrift How far its frequency wanders, in Hz over the square root of a second the chip plays.
 */
public record RfqTwinTransmon(String name, double frequency, double anharmonicity, double rabiFrequency, double t1, double t2, RfqTwinPhaseDirection phaseDirection, double residualPopulation, double frequencyDrift) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        JAVA_INT,
        MemoryLayout.paddingLayout(4),
        JAVA_DOUBLE,
        JAVA_DOUBLE);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
        memory.set(JAVA_DOUBLE, offset + 8, this.frequency);
        memory.set(JAVA_DOUBLE, offset + 16, this.anharmonicity);
        memory.set(JAVA_DOUBLE, offset + 24, this.rabiFrequency);
        memory.set(JAVA_DOUBLE, offset + 32, this.t1);
        memory.set(JAVA_DOUBLE, offset + 40, this.t2);
        memory.set(JAVA_INT, offset + 48, this.phaseDirection.value);
        memory.set(JAVA_DOUBLE, offset + 56, this.residualPopulation);
        memory.set(JAVA_DOUBLE, offset + 64, this.frequencyDrift);
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTwinTransmon read(MemorySegment memory, long offset) {
        String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        double frequencyNativeRead = memory.get(JAVA_DOUBLE, offset + 8);
        double anharmonicityNativeRead = memory.get(JAVA_DOUBLE, offset + 16);
        double rabiFrequencyNativeRead = memory.get(JAVA_DOUBLE, offset + 24);
        double t1NativeRead = memory.get(JAVA_DOUBLE, offset + 32);
        double t2NativeRead = memory.get(JAVA_DOUBLE, offset + 40);
        RfqTwinPhaseDirection phaseDirectionNativeRead = RfqTwinPhaseDirection.of(memory.get(JAVA_INT, offset + 48));
        double residualPopulationNativeRead = memory.get(JAVA_DOUBLE, offset + 56);
        double frequencyDriftNativeRead = memory.get(JAVA_DOUBLE, offset + 64);
        return new RfqTwinTransmon(nameNativeRead, frequencyNativeRead, anharmonicityNativeRead, rabiFrequencyNativeRead, t1NativeRead, t2NativeRead, phaseDirectionNativeRead, residualPopulationNativeRead, frequencyDriftNativeRead);
    }
}
