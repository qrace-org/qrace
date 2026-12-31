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
 * What a quantum computer allows in a booking.
 * @param minLength In seconds, as is the one below.
 * @param maxPerDay The bookings of one user that may start on a day, in UTC.
 * @param maxIdleTime How many seconds the user may run nothing before jobs of others are run meanwhile.
 * @param maxDaysAhead How far ahead a booking may start, in days.
 */
public record QraceBookingRules(double minLength, double maxLength, long maxPerDay, double maxIdleTime, long maxDaysAhead) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        JAVA_LONG,
        JAVA_DOUBLE,
        JAVA_LONG);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static QraceBookingRules read(MemorySegment memory, long offset) {
        double minLengthNativeRead = memory.get(JAVA_DOUBLE, offset + 0);
        double maxLengthNativeRead = memory.get(JAVA_DOUBLE, offset + 8);
        long maxPerDayNativeRead = memory.get(JAVA_LONG, offset + 16);
        double maxIdleTimeNativeRead = memory.get(JAVA_DOUBLE, offset + 24);
        long maxDaysAheadNativeRead = memory.get(JAVA_LONG, offset + 32);
        return new QraceBookingRules(minLengthNativeRead, maxLengthNativeRead, maxPerDayNativeRead, maxIdleTimeNativeRead, maxDaysAheadNativeRead);
    }
}
