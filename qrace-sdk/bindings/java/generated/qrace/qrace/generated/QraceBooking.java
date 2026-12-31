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
 * A time in which a quantum computer runs the jobs of one user.
 * @param id Zero-terminated text the bookings own, valid until they are freed, as is the one below.
 * @param userId Whose it is, or empty text: only they and administrators are told.
 * @param startsAt In seconds since 1970, in UTC, as is the one below.
 */
public record QraceBooking(String id, String userId, double startsAt, double endsAt) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        ADDRESS,
        JAVA_DOUBLE,
        JAVA_DOUBLE);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static QraceBooking read(MemorySegment memory, long offset) {
        String idNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        String userIdNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
        double startsAtNativeRead = memory.get(JAVA_DOUBLE, offset + 16);
        double endsAtNativeRead = memory.get(JAVA_DOUBLE, offset + 24);
        return new QraceBooking(idNativeRead, userIdNativeRead, startsAtNativeRead, endsAtNativeRead);
    }
}
