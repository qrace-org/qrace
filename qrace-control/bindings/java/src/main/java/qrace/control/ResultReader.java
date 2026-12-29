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

import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.stream.DoubleStream;
import java.util.stream.LongStream;
import qrace.control.QraceControlLayer.QraceControlAcquisitionResult;
import qrace.control.QraceControlLayer.QraceControlApi;
import qrace.control.QraceControlLayer.QraceControlResults;

/** Copies the results of a run out of the library. */
final class ResultReader {
    private ResultReader() {
    }

    /** Gives every result, by label. */
    static Map<String, AcquisitionResult> readAll(QraceControlResults handle) {
        Map<String, AcquisitionResult> results = new TreeMap<>();
        long count = QraceControlApi.resultsGetCount(handle);
        for (long index = 0; index < count; index++) {
            QraceControlAcquisitionResult result = QraceControlApi.resultsGet(handle, index);
            results.put(result.label(), read(result));
        }
        return Collections.unmodifiableMap(results);
    }

    /** Copies one result. */
    static AcquisitionResult read(QraceControlAcquisitionResult result) {
        AcquisitionProtocol protocol = AcquisitionProtocol.valueOf(result.protocol().name());
        BinMode binMode = BinMode.valueOf(result.binMode().name());
        int repetitions = Math.toIntExact(result.repetitions());
        return switch (result.kind()) {
            case IQ -> new AcquisitionResult.Iq(protocol, binMode, repetitions, readPoints(result));
            case THRESHOLDED ->
                new AcquisitionResult.Thresholded(protocol, binMode, repetitions, toList(result.values()));
            case COUNTS -> new AcquisitionResult.Counts(protocol, binMode, repetitions, toList(result.values()));
            case DISTRIBUTION -> new AcquisitionResult.Distribution(
                protocol, binMode, repetitions, toList(result.counts()), toList(result.occurrences()));
            case TIMES -> new AcquisitionResult.Times(protocol, binMode, repetitions, toList(result.values()));
            case TIME_TRACES ->
                new AcquisitionResult.TimeTraces(protocol, binMode, repetitions, readTraces(result));
        };
    }

    private static List<Complex> readPoints(QraceControlAcquisitionResult result) {
        double[] real = result.values();
        double[] imaginary = result.imaginary();
        List<Complex> points = new ArrayList<>(real.length);
        for (int index = 0; index < real.length; index++) {
            points.add(new Complex(real[index], imaginary[index]));
        }
        return Collections.unmodifiableList(points);
    }

    /** Cuts the times of all windows, which are one after the other, where each window ends. */
    private static List<List<Double>> readTraces(QraceControlAcquisitionResult result) {
        List<List<Double>> traces = new ArrayList<>();
        int start = 0;
        for (long traceEnd : result.traceEnds()) {
            int end = Math.toIntExact(traceEnd);
            traces.add(toList(Arrays.copyOfRange(result.values(), start, end)));
            start = end;
        }
        return Collections.unmodifiableList(traces);
    }

    private static List<Double> toList(double[] values) {
        return DoubleStream.of(values).boxed().toList();
    }

    private static List<Long> toList(long[] values) {
        return LongStream.of(values).boxed().toList();
    }
}
