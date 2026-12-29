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
 * One element of a run: `QRACE_TUNER_OK` with a null `message`, or the status and the message of why it is not
 * calibrated. Its pointers are valid until the run is freed.
 */
public record QraceTunerOutcome(String element, QraceTunerStatus status, String message) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_INT,
        MemoryLayout.paddingLayout(4),
        ADDRESS);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static QraceTunerOutcome read(MemorySegment memory, long offset) {
        String elementNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        QraceTunerStatus statusNativeRead = QraceTunerStatus.of(memory.get(JAVA_INT, offset + 8));
        String messageNativeRead = Memory.readText(memory.get(ADDRESS, offset + 16));
        return new QraceTunerOutcome(elementNativeRead, statusNativeRead, messageNativeRead);
    }
}
