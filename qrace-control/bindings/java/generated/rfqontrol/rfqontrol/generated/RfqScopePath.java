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
 * The raw input of one path: samples between -1 and 1, averaged over `avg_cnt` traces.
 */
public record RfqScopePath(double[] data, boolean isOutOfRange, long avgCnt) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_LONG,
        JAVA_BOOLEAN,
        MemoryLayout.paddingLayout(3),
        JAVA_INT);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqScopePath read(MemorySegment memory, long offset) {
        double[] dataNativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 0), memory.get(JAVA_LONG, offset + 8))];
        MemorySegment dataNativeReadView = Memory.view(memory.get(ADDRESS, offset + 0), dataNativeRead.length * 8L);
        for (int i = 0; i < dataNativeRead.length; i++) {
            dataNativeRead[i] = dataNativeReadView.get(JAVA_DOUBLE, i * 8L);
        }
        boolean isOutOfRangeNativeRead = memory.get(JAVA_BOOLEAN, offset + 16);
        long avgCntNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 20));
        return new RfqScopePath(dataNativeRead, isOutOfRangeNativeRead, avgCntNativeRead);
    }
}
