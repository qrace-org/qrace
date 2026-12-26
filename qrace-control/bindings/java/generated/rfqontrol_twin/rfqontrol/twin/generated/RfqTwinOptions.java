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
 * How a twin is started. Zeros and nulls are the defaults.
 * @param cluster The name the wiring gives the cluster; `cluster` if null.
 * @param port The cluster's local port; 0 picks a free one.
 * @param seed What the noise starts from, in place of the chip's `noise_seed`; the chip's if null.
 * @param modules `module_count` modules, each in a slot the wiring would give another module. Each other slot the wiring names gets the module it needs.
 * @param idn The answer to `*IDN?`; that of a cluster if null.
 * @param otherClusters `other_cluster_count` further clusters, besides `cluster`; none if 0.
 */
public record RfqTwinOptions(String cluster, int port, Long seed, RfqTwinModule[] modules, String idn, RfqTwinCluster[] otherClusters) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        JAVA_SHORT,
        MemoryLayout.paddingLayout(6),
        ADDRESS,
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        ADDRESS,
        JAVA_LONG);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Writes this where C reads it. What it points to lives as long as the arena. */
    void write(MemorySegment memory, long offset, Arena arena) {
        memory.set(ADDRESS, offset + 0, Memory.text(arena, this.cluster));
        memory.set(JAVA_SHORT, offset + 8, Memory.toU16(this.port));
        MemorySegment seedNative = MemorySegment.NULL;
        if (this.seed != null) {
            seedNative = arena.allocate(8L, 8L);
            seedNative.set(JAVA_LONG, 0, this.seed);
        }
        memory.set(ADDRESS, offset + 16, seedNative);
        MemorySegment modulesNative = Memory.allocate(arena, RfqTwinModule.SIZE, RfqTwinModule.ALIGNMENT, this.modules.length);
        for (int i = 0; i < this.modules.length; i++) {
            this.modules[i].write(modulesNative, i * RfqTwinModule.SIZE, arena);
        }
        memory.set(ADDRESS, offset + 24, modulesNative);
        memory.set(JAVA_LONG, offset + 32, Memory.length("module_count", modules.length));
        memory.set(ADDRESS, offset + 40, Memory.text(arena, this.idn));
        MemorySegment otherClustersNative = Memory.allocate(arena, RfqTwinCluster.SIZE, RfqTwinCluster.ALIGNMENT, this.otherClusters.length);
        for (int i = 0; i < this.otherClusters.length; i++) {
            this.otherClusters[i].write(otherClustersNative, i * RfqTwinCluster.SIZE, arena);
        }
        memory.set(ADDRESS, offset + 48, otherClustersNative);
        memory.set(JAVA_LONG, offset + 56, Memory.length("other_cluster_count", otherClusters.length));
    }
}
