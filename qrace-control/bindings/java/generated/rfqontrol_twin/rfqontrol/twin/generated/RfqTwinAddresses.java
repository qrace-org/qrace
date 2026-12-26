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
 * Where a twin's instruments listen, which a program connects to as to real instruments.
 * @param cluster The cluster's, as `HOST:PORT`.
 * @param racks `rack_count` racks, in the order of their names.
 * @param otherClusters `other_cluster_count` further clusters, in the order of their names.
 */
public record RfqTwinAddresses(String cluster, RfqTwinRack[] racks, RfqTwinClusterAddress[] otherClusters) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ADDRESS,
        ADDRESS,
        JAVA_LONG,
        ADDRESS,
        JAVA_LONG);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static RfqTwinAddresses read(MemorySegment memory, long offset) {
        String clusterNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
        RfqTwinRack[] racksNativeRead = new RfqTwinRack[Memory.count(memory.get(ADDRESS, offset + 8), memory.get(JAVA_LONG, offset + 16))];
        MemorySegment racksNativeReadView = Memory.view(memory.get(ADDRESS, offset + 8), racksNativeRead.length * RfqTwinRack.SIZE);
        for (int i = 0; i < racksNativeRead.length; i++) {
            racksNativeRead[i] = RfqTwinRack.read(racksNativeReadView, i * RfqTwinRack.SIZE);
        }
        RfqTwinClusterAddress[] otherClustersNativeRead = new RfqTwinClusterAddress[Memory.count(memory.get(ADDRESS, offset + 24), memory.get(JAVA_LONG, offset + 32))];
        MemorySegment otherClustersNativeReadView = Memory.view(memory.get(ADDRESS, offset + 24), otherClustersNativeRead.length * RfqTwinClusterAddress.SIZE);
        for (int i = 0; i < otherClustersNativeRead.length; i++) {
            otherClustersNativeRead[i] = RfqTwinClusterAddress.read(otherClustersNativeReadView, i * RfqTwinClusterAddress.SIZE);
        }
        return new RfqTwinAddresses(clusterNativeRead, racksNativeRead, otherClustersNativeRead);
    }
}
