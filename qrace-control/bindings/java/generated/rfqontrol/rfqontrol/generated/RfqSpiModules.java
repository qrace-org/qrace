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
 * The modules that were added to an SPI rack: the first `count` of `modules`, in the order of
 * their addresses.
 */
public record RfqSpiModules(RfqSpiModule[] modules) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        JAVA_LONG,
        MemoryLayout.sequenceLayout(15, RfqSpiModule.LAYOUT));
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqSpiModules read(MemorySegment memory, long offset) {
        RfqSpiModule[] modulesNativeRead = new RfqSpiModule[(int) Math.min(memory.get(JAVA_LONG, offset + 0), 15)];
        for (int i = 0; i < modulesNativeRead.length; i++) {
            modulesNativeRead[i] = RfqSpiModule.read(memory, offset + 8 + i * RfqSpiModule.SIZE);
        }
        return new RfqSpiModules(modulesNativeRead);
    }
}
