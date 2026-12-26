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
 * A cluster's answer to `*IDN?`. Its strings are the cluster handle's, valid until it is closed.
 * @param serial Null if the cluster did not report it.
 * @param firmwareVersion Null if the cluster did not report it.
 * @param scpiMajor The version of the SCPI command set the firmware speaks.
 */
public record RfqIdentity(String manufacturer, String model, String serial, String firmwareVersion, long scpiMajor, long scpiMinor) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        ADDRESS,
        ADDRESS,
        ADDRESS,
        JAVA_INT,
        JAVA_INT);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqIdentity read(MemorySegment memory, long offset) {
        String manufacturerNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        String modelNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
        String serialNativeRead = Memory.readText(memory.get(ADDRESS, offset + 16));
        String firmwareVersionNativeRead = Memory.readText(memory.get(ADDRESS, offset + 24));
        long scpiMajorNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 32));
        long scpiMinorNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 36));
        return new RfqIdentity(manufacturerNativeRead, modelNativeRead, serialNativeRead, firmwareVersionNativeRead, scpiMajorNativeRead, scpiMinorNativeRead);
    }
}
