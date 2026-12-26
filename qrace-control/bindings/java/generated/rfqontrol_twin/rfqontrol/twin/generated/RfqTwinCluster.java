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
// Generated from the abi.json of rfqontrol_twin by rfqontrol-bindgen. Do not edit.

package rfqontrol.twin.generated;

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
 * A further cluster of a twin of several. Zeros and nulls but for `name` are the defaults.
 * @param name The name the wiring gives it.
 * @param port Its local port; 0 picks a free one.
 * @param modules `module_count` modules, as those of `RfqTwinOptions`.
 */
public record RfqTwinCluster(String name, int port, RfqTwinModule[] modules) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_SHORT,
        MemoryLayout.paddingLayout(6),
        ADDRESS,
        JAVA_LONG);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
        memory.set(JAVA_SHORT, offset + 8, Memory.toU16(this.port));
        MemorySegment modulesNative = Memory.allocate(arena, RfqTwinModule.SIZE, RfqTwinModule.ALIGNMENT, this.modules.length);
        for (int i = 0; i < this.modules.length; i++) {
            this.modules[i].write(modulesNative, i * RfqTwinModule.SIZE, arena);
        }
        memory.set(ADDRESS, offset + 16, modulesNative);
        memory.set(JAVA_LONG, offset + 24, Memory.length("module_count", modules.length));
    }
}
