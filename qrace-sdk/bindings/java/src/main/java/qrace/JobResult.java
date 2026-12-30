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

package qrace;

import qrace.generated.QraceApi;
import qrace.generated.QraceCounts;
import qrace.generated.QraceJobResult;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.SortedMap;

/**
 * What the circuits of a job measured. Each is asked for by its place in the job, from 0. Its memory is given back
 * when it is closed, or some time after nothing uses it any more.
 */
public final class JobResult implements AutoCloseable {
    private final QraceJobResult handle;

    JobResult(QraceJobResult handle) {
        this.handle = handle;
    }

    /** How many times each circuit was run. */
    public long shots() {
        return QraceApi.jobResultGetShots(getHandle());
    }

    /** How far the backend worked out what it measured. */
    public MeasLevel measLevel() {
        return MeasLevel.valueOf(QraceApi.jobResultGetMeasLevel(getHandle()).name());
    }

    /** The counts of the first circuit: see {@link #getCounts(int)}. */
    public SortedMap<String, Long> getCounts() {
        return getCounts(0);
    }

    /**
     * Gives how many shots measured each value of the bits of a circuit, in the order of the values, at
     * {@link MeasLevel#CLASSIFIED}. A key has a character a bit, the first bit last. The map cannot be changed.
     */
    public SortedMap<String, Long> getCounts(int circuit) {
        int index = Arguments.checkCount(circuit, "circuit");
        try (QraceCounts counts = QraceApi.jobResultGetCounts(getHandle(), index)) {
            return Counts.read(counts);
        }
    }

    /** The bits of each shot of the first circuit: see {@link #getMemory(int)}. */
    public List<String> getMemory() {
        return getMemory(0);
    }

    /**
     * Gives the value of the bits of a circuit in each shot, in the order they were run, at
     * {@link MeasLevel#CLASSIFIED}.
     */
    public List<String> getMemory(int circuit) {
        int index = Arguments.checkCount(circuit, "circuit");
        return List.of(QraceApi.jobResultGetMemory(getHandle(), index).split("\n", -1));
    }

    /** The points of the first circuit: see {@link #getPoints(int)}. */
    public List<List<Complex>> getPoints() {
        return getPoints(0);
    }

    /**
     * Gives the points of each measured bit of a circuit, the lowest bit first, at {@link MeasLevel#KERNELED} and
     * {@link MeasLevel#RAW}. A bit has a point for each shot, or only their mean; of a raw signal, one for each
     * nanosecond.
     */
    public List<List<Complex>> getPoints(int circuit) {
        int index = Arguments.checkCount(circuit, "circuit");
        long bitCount = QraceApi.jobResultGetMeasuredBitCount(getHandle(), index);
        List<List<Complex>> pointsOfBits = new ArrayList<>();
        for (long bit = 0; bit < bitCount; bit++) {
            pointsOfBits.add(Complex.read(QraceApi.jobResultGetPoints(getHandle(), index, bit)));
        }
        return Collections.unmodifiableList(pointsOfBits);
    }

    /** Gives the memory of the result back now. */
    @Override
    public void close() {
        handle.close();
    }

    private QraceJobResult getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the result is closed");
        }
        return handle;
    }
}
