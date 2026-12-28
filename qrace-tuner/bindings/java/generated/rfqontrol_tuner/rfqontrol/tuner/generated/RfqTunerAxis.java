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
 * What a sweep steps through. Its pointers are valid until what holds the dataset is freed.
 * @param attributes Its attributes, a JSON object.
 */
public record RfqTunerAxis(String name, double[] values, String attributes) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        ADDRESS,
        JAVA_LONG,
        ADDRESS);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTunerAxis read(MemorySegment memory, long offset) {
        String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        double[] valuesNativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 8), memory.get(JAVA_LONG, offset + 16))];
        MemorySegment valuesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 8), valuesNativeRead.length * 8L);
        for (int i = 0; i < valuesNativeRead.length; i++) {
            valuesNativeRead[i] = valuesNativeReadView.get(JAVA_DOUBLE, i * 8L);
        }
        String attributesNativeRead = Memory.readText(memory.get(ADDRESS, offset + 24));
        return new RfqTunerAxis(nameNativeRead, valuesNativeRead, attributesNativeRead);
    }
}
