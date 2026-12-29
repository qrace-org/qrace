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

import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.stream.DoubleStream;
import java.util.stream.LongStream;
import qrace.control.QraceControlLayer.QraceControlAcquisition;
import qrace.control.QraceControlLayer.QraceControlAcquisitions;
import qrace.control.QraceControlLayer.QraceControlApi;
import qrace.control.QraceControlLayer.QraceControlScopePath;

/**
 * What a sequencer acquired under one name.
 *
 * @param index The number the program refers to it by.
 * @param scopePath0 The raw input of path 0.
 * @param scopePath1 The raw input of path 1.
 * @param integrationPath0 What each bin integrated on path 0.
 * @param integrationPath1 What each bin integrated on path 1.
 * @param threshold The fraction of each bin that was above the threshold.
 * @param avgCnt How many times each bin was acquired into.
 */
public record Acquisition(
        int index,
        ScopePath scopePath0,
        ScopePath scopePath1,
        List<Double> integrationPath0,
        List<Double> integrationPath1,
        List<Double> threshold,
        List<Long> avgCnt) {
    /**
     * The raw input of one path.
     *
     * @param data Each sample, from -1 to 1.
     * @param isOutOfRange Whether the input went past what the module measures.
     * @param avgCnt How many traces the samples are the average of.
     */
    public record ScopePath(List<Double> data, boolean isOutOfRange, long avgCnt) {
    }

    /** Copies what a sequencer acquired out of the library, by the name of each acquisition. */
    static Map<String, Acquisition> readAll(QraceControlAcquisitions handle) {
        Map<String, Acquisition> acquisitions = new TreeMap<>();
        long count = QraceControlApi.acquisitionsGetCount(handle);
        for (long index = 0; index < count; index++) {
            QraceControlAcquisition acquisition = QraceControlApi.acquisitionsGet(handle, index);
            acquisitions.put(acquisition.name(), read(acquisition));
        }
        return Collections.unmodifiableMap(acquisitions);
    }

    private static Acquisition read(QraceControlAcquisition acquisition) {
        return new Acquisition(
            Math.toIntExact(acquisition.index()),
            read(acquisition.scopePath0()),
            read(acquisition.scopePath1()),
            toList(acquisition.integrationPath0()),
            toList(acquisition.integrationPath1()),
            toList(acquisition.threshold()),
            LongStream.of(acquisition.avgCnt()).boxed().toList());
    }

    private static ScopePath read(QraceControlScopePath path) {
        return new ScopePath(toList(path.data()), path.isOutOfRange(), path.avgCnt());
    }

    private static List<Double> toList(double[] values) {
        return DoubleStream.of(values).boxed().toList();
    }
}
