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
 * What a server says of a quantum computer.
 * @param name Zero-terminated text the backend owns, valid until it is freed, as are the two below.
 * @param description What its owners say of it, or empty text.
 */
public record QraceBackendInfo(String name, String version, String description, long numQubits, boolean isOnline, boolean isSimulator) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        ADDRESS,
        ADDRESS,
        JAVA_LONG,
        JAVA_BOOLEAN,
        JAVA_BOOLEAN,
        MemoryLayout.paddingLayout(6));
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static QraceBackendInfo read(MemorySegment memory, long offset) {
        String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        String versionNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
        String descriptionNativeRead = Memory.readText(memory.get(ADDRESS, offset + 16));
        long numQubitsNativeRead = memory.get(JAVA_LONG, offset + 24);
        boolean isOnlineNativeRead = memory.get(JAVA_BOOLEAN, offset + 32);
        boolean isSimulatorNativeRead = memory.get(JAVA_BOOLEAN, offset + 33);
        return new QraceBackendInfo(nameNativeRead, versionNativeRead, descriptionNativeRead, numQubitsNativeRead, isOnlineNativeRead, isSimulatorNativeRead);
    }
}
