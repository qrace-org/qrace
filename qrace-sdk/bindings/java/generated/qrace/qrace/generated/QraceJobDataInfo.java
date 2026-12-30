// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

package qrace.generated;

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
 * How a job was measured.
 * @param jobId Zero-terminated text the data own, valid until they are freed.
 * @param shots How many times each circuit was run.
 */
public record QraceJobDataInfo(String jobId, QraceMeasLevel measLevel, QraceMeasReturnType measReturn, long shots, long measurementCount) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_INT,
        JAVA_INT,
        JAVA_LONG,
        JAVA_LONG);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static QraceJobDataInfo read(MemorySegment memory, long offset) {
        String jobIdNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        QraceMeasLevel measLevelNativeRead = QraceMeasLevel.of(memory.get(JAVA_INT, offset + 8));
        QraceMeasReturnType measReturnNativeRead = QraceMeasReturnType.of(memory.get(JAVA_INT, offset + 12));
        long shotsNativeRead = memory.get(JAVA_LONG, offset + 16);
        long measurementCountNativeRead = memory.get(JAVA_LONG, offset + 24);
        return new QraceJobDataInfo(jobIdNativeRead, measLevelNativeRead, measReturnNativeRead, shotsNativeRead, measurementCountNativeRead);
    }
}
