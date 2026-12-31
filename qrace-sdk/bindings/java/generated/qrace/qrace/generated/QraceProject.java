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
 * A group of users with time on the backends of a cloud.
 * @param id Zero-terminated text the projects own, valid until they are freed, as are the two below.
 * @param description It may be empty text.
 * @param isPersonal Whether it is the one that a user has to themselves.
 * @param isActive Whether it may run jobs.
 * @param isPulseAllowed Whether its jobs may have pulses of their own.
 * @param qpuSeconds The seconds left on the backends, which its last job may have made negative.
 */
public record QraceProject(String id, String name, String description, boolean isPersonal, boolean isActive, boolean isPulseAllowed, double qpuSeconds) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        ADDRESS,
        ADDRESS,
        JAVA_BOOLEAN,
        JAVA_BOOLEAN,
        JAVA_BOOLEAN,
        MemoryLayout.paddingLayout(5),
        JAVA_DOUBLE);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static QraceProject read(MemorySegment memory, long offset) {
        String idNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
        String descriptionNativeRead = Memory.readText(memory.get(ADDRESS, offset + 16));
        boolean isPersonalNativeRead = memory.get(JAVA_BOOLEAN, offset + 24);
        boolean isActiveNativeRead = memory.get(JAVA_BOOLEAN, offset + 25);
        boolean isPulseAllowedNativeRead = memory.get(JAVA_BOOLEAN, offset + 26);
        double qpuSecondsNativeRead = memory.get(JAVA_DOUBLE, offset + 32);
        return new QraceProject(idNativeRead, nameNativeRead, descriptionNativeRead, isPersonalNativeRead, isActiveNativeRead, isPulseAllowedNativeRead, qpuSecondsNativeRead);
    }
}
