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
 * One named acquisition of a sequencer, in the layout qblox-instruments returns. Its pointers are
 * into an `RfqAcquisitions`, and valid until that is freed; an empty array is null, with a length
 * of 0. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0.
 * @param name Zero-terminated.
 * @param integrationPath0 The integrated input of each path, one value per bin.
 */
public record RfqAcquisition(String name, long index, RfqScopePath scopePath0, RfqScopePath scopePath1, double[] integrationPath0, double[] integrationPath1, double[] threshold, long[] avgCnt) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_INT,
        MemoryLayout.paddingLayout(4),
        RfqScopePath.LAYOUT,
        RfqScopePath.LAYOUT,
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

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqAcquisition read(MemorySegment memory, long offset) {
        String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        long indexNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 8));
        RfqScopePath scopePath0NativeRead = RfqScopePath.read(memory, offset + 16);
        RfqScopePath scopePath1NativeRead = RfqScopePath.read(memory, offset + 40);
        double[] integrationPath0NativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 64), memory.get(JAVA_LONG, offset + 72))];
        MemorySegment integrationPath0NativeReadView = Memory.view(memory.get(ADDRESS, offset + 64), integrationPath0NativeRead.length * 8L);
        for (int i = 0; i < integrationPath0NativeRead.length; i++) {
            integrationPath0NativeRead[i] = integrationPath0NativeReadView.get(JAVA_DOUBLE, i * 8L);
        }
        double[] integrationPath1NativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 80), memory.get(JAVA_LONG, offset + 88))];
        MemorySegment integrationPath1NativeReadView = Memory.view(memory.get(ADDRESS, offset + 80), integrationPath1NativeRead.length * 8L);
        for (int i = 0; i < integrationPath1NativeRead.length; i++) {
            integrationPath1NativeRead[i] = integrationPath1NativeReadView.get(JAVA_DOUBLE, i * 8L);
        }
        double[] thresholdNativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 96), memory.get(JAVA_LONG, offset + 104))];
        MemorySegment thresholdNativeReadView = Memory.view(memory.get(ADDRESS, offset + 96), thresholdNativeRead.length * 8L);
        for (int i = 0; i < thresholdNativeRead.length; i++) {
            thresholdNativeRead[i] = thresholdNativeReadView.get(JAVA_DOUBLE, i * 8L);
        }
        long[] avgCntNativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 112), memory.get(JAVA_LONG, offset + 120))];
        MemorySegment avgCntNativeReadView = Memory.view(memory.get(ADDRESS, offset + 112), avgCntNativeRead.length * 4L);
        for (int i = 0; i < avgCntNativeRead.length; i++) {
            avgCntNativeRead[i] = Integer.toUnsignedLong(avgCntNativeReadView.get(JAVA_INT, i * 4L));
        }
        return new RfqAcquisition(nameNativeRead, indexNativeRead, scopePath0NativeRead, scopePath1NativeRead, integrationPath0NativeRead, integrationPath1NativeRead, thresholdNativeRead, avgCntNativeRead);
    }
}
