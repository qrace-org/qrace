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
 * A value that replaces the device configuration's for one gate, by qblox-scheduler's name,
 * such as `amp180`. `kind`, an `RfqOverrideKind`, says which of the values it is.
 * @param name Zero-terminated.
 * @param text Zero-terminated, or null if `kind` is not `RFQ_OVERRIDE_TEXT`.
 */
public record RfqDeviceOverride(String name, long kind, double number, String text, boolean flag) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_INT,
        MemoryLayout.paddingLayout(4),
        JAVA_DOUBLE,
        ADDRESS,
        JAVA_BOOLEAN,
        MemoryLayout.paddingLayout(7));
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
        memory.set(JAVA_INT, offset + 8, Memory.toU32(this.kind));
        memory.set(JAVA_DOUBLE, offset + 16, this.number);
        memory.set(ADDRESS, offset + 24, Memory.text(arena, this.text));
        memory.set(JAVA_BOOLEAN, offset + 32, this.flag);
    }
}
