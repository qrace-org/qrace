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
 * A sequencer's status. Its pointers are into an `RfqSequencerReport`, and valid until that is
 * freed; a list of no flags is null, with a count of 0.
 * @param exitCode Zero on firmware that reports none.
 * @param log Zero-terminated, and empty if there is nothing in it.
 */
public record RfqSequencerStatus(RfqSequencerStatuses status, RfqSequencerStates state, int exitCode, String[] infoFlags, String[] warnFlags, String[] errFlags, String log) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        JAVA_INT,
        JAVA_INT,
        JAVA_INT,
        MemoryLayout.paddingLayout(4),
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        JAVA_LONG,
        ADDRESS);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqSequencerStatus read(MemorySegment memory, long offset) {
        RfqSequencerStatuses statusNativeRead = RfqSequencerStatuses.of(memory.get(JAVA_INT, offset + 0));
        RfqSequencerStates stateNativeRead = RfqSequencerStates.of(memory.get(JAVA_INT, offset + 4));
        int exitCodeNativeRead = memory.get(JAVA_INT, offset + 8);
        String[] infoFlagsNativeRead = new String[Memory.count(memory.get(ADDRESS, offset + 16), memory.get(JAVA_LONG, offset + 24))];
        MemorySegment infoFlagsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 16), infoFlagsNativeRead.length * 8L);
        for (int i = 0; i < infoFlagsNativeRead.length; i++) {
            infoFlagsNativeRead[i] = Memory.readText(infoFlagsNativeReadView.get(ADDRESS, i * 8L));
        }
        String[] warnFlagsNativeRead = new String[Memory.count(memory.get(ADDRESS, offset + 32), memory.get(JAVA_LONG, offset + 40))];
        MemorySegment warnFlagsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 32), warnFlagsNativeRead.length * 8L);
        for (int i = 0; i < warnFlagsNativeRead.length; i++) {
            warnFlagsNativeRead[i] = Memory.readText(warnFlagsNativeReadView.get(ADDRESS, i * 8L));
        }
        String[] errFlagsNativeRead = new String[Memory.count(memory.get(ADDRESS, offset + 48), memory.get(JAVA_LONG, offset + 56))];
        MemorySegment errFlagsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 48), errFlagsNativeRead.length * 8L);
        for (int i = 0; i < errFlagsNativeRead.length; i++) {
            errFlagsNativeRead[i] = Memory.readText(errFlagsNativeReadView.get(ADDRESS, i * 8L));
        }
        String logNativeRead = Memory.readText(memory.get(ADDRESS, offset + 64));
        return new RfqSequencerStatus(statusNativeRead, stateNativeRead, exitCodeNativeRead, infoFlagsNativeRead, warnFlagsNativeRead, errFlagsNativeRead, logNativeRead);
    }
}
