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
// Generated from the abi.json of qrace_tuner by qrace-control-bindgen. Do not edit.

package qrace.tuner.generated;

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
 * A node of a tune starting, for its elements, or ending. Its pointers are valid until the tune's next event is
 * asked for.
 * @param elements The qubits or couplers the node runs for, or ran for.
 */
public record QraceTunerEvent(QraceTunerEventKind kind, String node, String[] elements) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        JAVA_INT,
        MemoryLayout.paddingLayout(4),
        ADDRESS,
        ADDRESS,
        JAVA_LONG);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static QraceTunerEvent read(MemorySegment memory, long offset) {
        QraceTunerEventKind kindNativeRead = QraceTunerEventKind.of(memory.get(JAVA_INT, offset + 0));
        String nodeNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
        String[] elementsNativeRead = new String[Memory.count(memory.get(ADDRESS, offset + 16), memory.get(JAVA_LONG, offset + 24))];
        MemorySegment elementsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 16), elementsNativeRead.length * 8L);
        for (int i = 0; i < elementsNativeRead.length; i++) {
            elementsNativeRead[i] = Memory.readText(elementsNativeReadView.get(ADDRESS, i * 8L));
        }
        return new QraceTunerEvent(kindNativeRead, nodeNativeRead, elementsNativeRead);
    }
}
