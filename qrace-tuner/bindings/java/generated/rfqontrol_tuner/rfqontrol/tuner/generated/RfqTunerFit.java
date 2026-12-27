// This code is part of rfqontrol-tuner.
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
// Generated from the abi.json of rfqontrol_tuner by rfqontrol-bindgen. Do not edit.

package rfqontrol.tuner.generated;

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
 * A value an analysis found, with its standard error if the fit gives one. `name` is valid until what holds
 * it is freed.
 * @param error_ The standard error, if `has_error`.
 */
public record RfqTunerFit(String name, double value, double error_, boolean hasError) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_DOUBLE,
        JAVA_DOUBLE,
        JAVA_BOOLEAN,
        MemoryLayout.paddingLayout(7));
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTunerFit read(MemorySegment memory, long offset) {
        String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        double valueNativeRead = memory.get(JAVA_DOUBLE, offset + 8);
        double errorNativeRead = memory.get(JAVA_DOUBLE, offset + 16);
        boolean hasErrorNativeRead = memory.get(JAVA_BOOLEAN, offset + 24);
        return new RfqTunerFit(nameNativeRead, valueNativeRead, errorNativeRead, hasErrorNativeRead);
    }
}
