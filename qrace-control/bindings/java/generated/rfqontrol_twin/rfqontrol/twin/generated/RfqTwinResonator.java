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
 * A transmon's readout resonator, by the name of its transmon.
 * @param frequency Of its dip with its transmon in |0&gt;, at a weak readout, in Hz.
 * @param dispersiveShift The shift of its dip, in Hz, with its transmon in |1&gt;; not 0.
 * @param bareFrequency Of its dip at a readout too strong for the transmon to shift it, in Hz.
 * @param criticalAmplitude The amplitude at the chip at which its dip is half way to its bare frequency.
 */
public record RfqTwinResonator(String name, double frequency, double dispersiveShift, double bareFrequency, double criticalAmplitude, double internalQuality, double couplingQuality) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        JAVA_DOUBLE);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
        memory.set(JAVA_DOUBLE, offset + 8, this.frequency);
        memory.set(JAVA_DOUBLE, offset + 16, this.dispersiveShift);
        memory.set(JAVA_DOUBLE, offset + 24, this.bareFrequency);
        memory.set(JAVA_DOUBLE, offset + 32, this.criticalAmplitude);
        memory.set(JAVA_DOUBLE, offset + 40, this.internalQuality);
        memory.set(JAVA_DOUBLE, offset + 48, this.couplingQuality);
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTwinResonator read(MemorySegment memory, long offset) {
        String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        double frequencyNativeRead = memory.get(JAVA_DOUBLE, offset + 8);
        double dispersiveShiftNativeRead = memory.get(JAVA_DOUBLE, offset + 16);
        double bareFrequencyNativeRead = memory.get(JAVA_DOUBLE, offset + 24);
        double criticalAmplitudeNativeRead = memory.get(JAVA_DOUBLE, offset + 32);
        double internalQualityNativeRead = memory.get(JAVA_DOUBLE, offset + 40);
        double couplingQualityNativeRead = memory.get(JAVA_DOUBLE, offset + 48);
        return new RfqTwinResonator(nameNativeRead, frequencyNativeRead, dispersiveShiftNativeRead, bareFrequencyNativeRead, criticalAmplitudeNativeRead, internalQualityNativeRead, couplingQualityNativeRead);
    }
}
