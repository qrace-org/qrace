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
 * What a user asked a cloud for, and what became of it.
 * @param id Zero-terminated text the requests own, valid until they are freed, as is each below.
 * @param kind What it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`.
 * @param projectName The name of the project it is about.
 * @param qpuSeconds The seconds that it asks for, or 0 if it is for something else.
 * @param reason Why, as its user said.
 * @param answer What the one who decided had to say, or empty text.
 * @param grantedQpuSeconds The seconds that it was granted, or 0.
 * @param createdAt In seconds since 1970, in UTC.
 */
public record QraceRequest(String id, String kind, String projectName, double qpuSeconds, String reason, QraceRequestStatus status, String answer, double grantedQpuSeconds, double createdAt) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        ADDRESS,
        ADDRESS,
        JAVA_DOUBLE,
        ADDRESS,
        JAVA_INT,
        MemoryLayout.paddingLayout(4),
        ADDRESS,
        JAVA_DOUBLE,
        JAVA_DOUBLE);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static QraceRequest read(MemorySegment memory, long offset) {
        String idNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        String kindNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
        String projectNameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 16));
        double qpuSecondsNativeRead = memory.get(JAVA_DOUBLE, offset + 24);
        String reasonNativeRead = Memory.readText(memory.get(ADDRESS, offset + 32));
        QraceRequestStatus statusNativeRead = QraceRequestStatus.of(memory.get(JAVA_INT, offset + 40));
        String answerNativeRead = Memory.readText(memory.get(ADDRESS, offset + 48));
        double grantedQpuSecondsNativeRead = memory.get(JAVA_DOUBLE, offset + 56);
        double createdAtNativeRead = memory.get(JAVA_DOUBLE, offset + 64);
        return new QraceRequest(idNativeRead, kindNativeRead, projectNameNativeRead, qpuSecondsNativeRead, reasonNativeRead, statusNativeRead, answerNativeRead, grantedQpuSecondsNativeRead, createdAtNativeRead);
    }
}
