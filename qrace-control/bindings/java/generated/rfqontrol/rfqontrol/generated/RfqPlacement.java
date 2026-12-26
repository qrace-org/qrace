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
 * Where an operation goes: `rel_time` seconds from the point `ref_pt` of the operation
 * labelled `ref_op` to its own point `ref_pt_new`. All zero and null, it starts when the one
 * before it ends, or at the start of the schedule for the first.
 * @param label The name others refer to it by, or null.
 * @param refOp The label of the operation it is placed against, or null for the one before it.
 * @param refPt An `RfqReferencePoint`, or 0 for the end.
 * @param refPtNew An `RfqReferencePoint`, or 0 for the start.
 */
public record RfqPlacement(String label, double relTime, String refOp, long refPt, long refPtNew) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_DOUBLE,
        ADDRESS,
        JAVA_INT,
        JAVA_INT);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.label));
        memory.set(JAVA_DOUBLE, offset + 8, this.relTime);
        memory.set(ADDRESS, offset + 16, Memory.text(arena, this.refOp));
        memory.set(JAVA_INT, offset + 24, Memory.toU32(this.refPt));
        memory.set(JAVA_INT, offset + 28, Memory.toU32(this.refPtNew));
    }
}
