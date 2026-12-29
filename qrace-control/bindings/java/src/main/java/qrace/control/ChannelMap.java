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

package qrace.control;

import java.util.List;
import java.util.stream.LongStream;
import qrace.control.QraceControlLayer.QraceControlChannelMap;

/**
 * The outputs, or the inputs, that each path of a sequencer is connected to. Two empty lists disconnect it.
 *
 * @param path0 Those of path 0.
 * @param path1 Those of path 1.
 */
public record ChannelMap(List<Integer> path0, List<Integer> path1) {
    /** Copies the lists. */
    public ChannelMap {
        path0 = List.copyOf(path0);
        path1 = List.copyOf(path1);
    }

    static ChannelMap read(QraceControlChannelMap map) {
        return new ChannelMap(toList(map.path0()), toList(map.path1()));
    }

    QraceControlChannelMap toLayer() {
        return new QraceControlChannelMap(toArray(path0), toArray(path1));
    }

    private static List<Integer> toList(long[] channels) {
        return LongStream.of(channels).mapToObj(Math::toIntExact).toList();
    }

    private static long[] toArray(List<Integer> channels) {
        return channels.stream().mapToLong(Integer::longValue).toArray();
    }
}
