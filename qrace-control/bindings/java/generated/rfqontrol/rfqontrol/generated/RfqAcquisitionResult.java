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
// Generated from the abi.json of rfqontrol by rfqontrol-bindgen. Do not edit.

package rfqontrol.generated;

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
 * What one acquisition label measured. Its pointers are into an `RfqResults`, and valid until
 * that is freed; those of arrays a kind of values does not use are null, with a length of 0. A
 * value nothing was acquired for is NaN.
 * @param label The acquisition label, zero-terminated.
 * @param repetitions How many repetitions the values hold: 1 if they were averaged into one.
 * @param values The values, or the I of points in the IQ plane.
 * @param imaginary The Q of points in the IQ plane, as many as `values`.
 * @param counts Of a distribution: each count of triggers, and how many repetitions had it.
 * @param traceEnds Of time traces: where each window's times end in `values`.
 */
public record RfqAcquisitionResult(String label, RfqAcquisitionProtocol protocol, RfqBinMode binMode, long repetitions, RfqValuesKind kind, double[] values, double[] imaginary, long[] counts, long[] occurrences, long[] traceEnds) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_INT,
        JAVA_INT,
        JAVA_INT,
        JAVA_INT,
        ADDRESS,
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        JAVA_LONG);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.label));
        memory.set(JAVA_INT, offset + 8, this.protocol.value);
        memory.set(JAVA_INT, offset + 12, this.binMode.value);
        memory.set(JAVA_INT, offset + 16, Memory.toU32(this.repetitions));
        memory.set(JAVA_INT, offset + 20, this.kind.value);
        MemorySegment valuesNative = Memory.allocate(arena, 8L, 8L, this.values.length);
        for (int i = 0; i < this.values.length; i++) {
            valuesNative.set(JAVA_DOUBLE, i * 8L, this.values[i]);
        }
        memory.set(ADDRESS, offset + 24, valuesNative);
        MemorySegment imaginaryNative = Memory.allocate(arena, 8L, 8L, this.imaginary.length);
        for (int i = 0; i < this.imaginary.length; i++) {
            imaginaryNative.set(JAVA_DOUBLE, i * 8L, this.imaginary[i]);
        }
        memory.set(ADDRESS, offset + 32, imaginaryNative);
        memory.set(JAVA_LONG, offset + 40, Memory.length("length", values.length, imaginary.length));
        MemorySegment countsNative = Memory.allocate(arena, 4L, 4L, this.counts.length);
        for (int i = 0; i < this.counts.length; i++) {
            countsNative.set(JAVA_INT, i * 4L, Memory.toU32(this.counts[i]));
        }
        memory.set(ADDRESS, offset + 48, countsNative);
        MemorySegment occurrencesNative = Memory.allocate(arena, 4L, 4L, this.occurrences.length);
        for (int i = 0; i < this.occurrences.length; i++) {
            occurrencesNative.set(JAVA_INT, i * 4L, Memory.toU32(this.occurrences[i]));
        }
        memory.set(ADDRESS, offset + 56, occurrencesNative);
        memory.set(JAVA_LONG, offset + 64, Memory.length("distribution_length", counts.length, occurrences.length));
        MemorySegment traceEndsNative = Memory.allocate(arena, 8L, 8L, this.traceEnds.length);
        for (int i = 0; i < this.traceEnds.length; i++) {
            traceEndsNative.set(JAVA_LONG, i * 8L, this.traceEnds[i]);
        }
        memory.set(ADDRESS, offset + 72, traceEndsNative);
        memory.set(JAVA_LONG, offset + 80, Memory.length("trace_count", traceEnds.length));
    }

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqAcquisitionResult read(MemorySegment memory, long offset) {
        String labelNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        RfqAcquisitionProtocol protocolNativeRead = RfqAcquisitionProtocol.of(memory.get(JAVA_INT, offset + 8));
        RfqBinMode binModeNativeRead = RfqBinMode.of(memory.get(JAVA_INT, offset + 12));
        long repetitionsNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 16));
        RfqValuesKind kindNativeRead = RfqValuesKind.of(memory.get(JAVA_INT, offset + 20));
        double[] valuesNativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 24), memory.get(JAVA_LONG, offset + 40))];
        MemorySegment valuesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 24), valuesNativeRead.length * 8L);
        for (int i = 0; i < valuesNativeRead.length; i++) {
            valuesNativeRead[i] = valuesNativeReadView.get(JAVA_DOUBLE, i * 8L);
        }
        double[] imaginaryNativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 32), memory.get(JAVA_LONG, offset + 40))];
        MemorySegment imaginaryNativeReadView = Memory.view(memory.get(ADDRESS, offset + 32), imaginaryNativeRead.length * 8L);
        for (int i = 0; i < imaginaryNativeRead.length; i++) {
            imaginaryNativeRead[i] = imaginaryNativeReadView.get(JAVA_DOUBLE, i * 8L);
        }
        long[] countsNativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 48), memory.get(JAVA_LONG, offset + 64))];
        MemorySegment countsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 48), countsNativeRead.length * 4L);
        for (int i = 0; i < countsNativeRead.length; i++) {
            countsNativeRead[i] = Integer.toUnsignedLong(countsNativeReadView.get(JAVA_INT, i * 4L));
        }
        long[] occurrencesNativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 56), memory.get(JAVA_LONG, offset + 64))];
        MemorySegment occurrencesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 56), occurrencesNativeRead.length * 4L);
        for (int i = 0; i < occurrencesNativeRead.length; i++) {
            occurrencesNativeRead[i] = Integer.toUnsignedLong(occurrencesNativeReadView.get(JAVA_INT, i * 4L));
        }
        long[] traceEndsNativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 72), memory.get(JAVA_LONG, offset + 80))];
        MemorySegment traceEndsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 72), traceEndsNativeRead.length * 8L);
        for (int i = 0; i < traceEndsNativeRead.length; i++) {
            traceEndsNativeRead[i] = traceEndsNativeReadView.get(JAVA_LONG, i * 8L);
        }
        return new RfqAcquisitionResult(labelNativeRead, protocolNativeRead, binModeNativeRead, repetitionsNativeRead, kindNativeRead, valuesNativeRead, imaginaryNativeRead, countsNativeRead, occurrencesNativeRead, traceEndsNativeRead);
    }
}
