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
import java.util.Map;
import java.util.Objects;
import qrace.control.QraceControlLayer.QraceControlAcquisitionProtocol;
import qrace.control.QraceControlLayer.QraceControlAcquisitionResult;
import qrace.control.QraceControlLayer.QraceControlBinMode;
import qrace.control.QraceControlLayer.QraceControlValuesKind;

/** Copies the results of a run into what the library takes, as {@link ResultReader} copies them out. */
final class ResultWriter {
    private static final double[] NO_NUMBERS = new double[0];
    private static final long[] NO_COUNTS = new long[0];

    private ResultWriter() {
    }

    /** Gives every result with its label. */
    static QraceControlAcquisitionResult[] writeAll(Map<String, AcquisitionResult> results) {
        Objects.requireNonNull(results, "results");
        return results.entrySet().stream()
            .map(entry -> write(entry.getKey(), entry.getValue()))
            .toArray(QraceControlAcquisitionResult[]::new);
    }

    /** Copies one result. */
    static QraceControlAcquisitionResult write(String label, AcquisitionResult result) {
        Arguments.checkText(label, "the label of a result");
        Objects.requireNonNull(result, "the result of '" + label + "'");
        return switch (result) {
            case AcquisitionResult.Iq iq -> writePoints(label, iq);
            case AcquisitionResult.Thresholded thresholded ->
                writeNumbers(label, result, QraceControlValuesKind.THRESHOLDED, thresholded.values());
            case AcquisitionResult.Counts counts ->
                writeNumbers(label, result, QraceControlValuesKind.COUNTS, counts.values());
            case AcquisitionResult.Times times -> writeNumbers(label, result, QraceControlValuesKind.TIMES, times.values());
            case AcquisitionResult.Distribution distribution -> make(
                label, result, QraceControlValuesKind.DISTRIBUTION, NO_NUMBERS, NO_NUMBERS,
                toArray(distribution.counts()), toArray(distribution.occurrences()), NO_COUNTS);
            case AcquisitionResult.TimeTraces traces -> writeTraces(label, traces);
        };
    }

    private static QraceControlAcquisitionResult writePoints(String label, AcquisitionResult.Iq result) {
        double[] real = result.values().stream().mapToDouble(Complex::real).toArray();
        double[] imaginary = result.values().stream().mapToDouble(Complex::imaginary).toArray();
        return make(label, result, QraceControlValuesKind.IQ, real, imaginary, NO_COUNTS, NO_COUNTS, NO_COUNTS);
    }

    private static QraceControlAcquisitionResult writeNumbers(
            String label, AcquisitionResult result, QraceControlValuesKind kind, List<Double> values) {
        return make(label, result, kind, toNumbers(values), NO_NUMBERS, NO_COUNTS, NO_COUNTS, NO_COUNTS);
    }

    /** Puts the times of all windows one after the other, with where each window ends. */
    private static QraceControlAcquisitionResult writeTraces(String label, AcquisitionResult.TimeTraces result) {
        List<List<Double>> traces = result.values();
        double[] times = traces.stream().flatMap(List::stream).mapToDouble(Double::doubleValue).toArray();
        long[] traceEnds = new long[traces.size()];
        long end = 0;
        for (int index = 0; index < traceEnds.length; index++) {
            end += traces.get(index).size();
            traceEnds[index] = end;
        }
        return make(label, result, QraceControlValuesKind.TIME_TRACES, times, NO_NUMBERS, NO_COUNTS, NO_COUNTS, traceEnds);
    }

    private static QraceControlAcquisitionResult make(
            String label, AcquisitionResult result, QraceControlValuesKind kind, double[] values, double[] imaginary,
            long[] counts, long[] occurrences, long[] traceEnds) {
        QraceControlAcquisitionProtocol protocol = QraceControlAcquisitionProtocol.valueOf(result.protocol().name());
        QraceControlBinMode binMode = QraceControlBinMode.valueOf(result.binMode().name());
        return new QraceControlAcquisitionResult(
            label, protocol, binMode, result.repetitions(), kind, values, imaginary, counts, occurrences,
            traceEnds);
    }

    private static double[] toNumbers(List<Double> values) {
        return values.stream().mapToDouble(Double::doubleValue).toArray();
    }

    private static long[] toArray(List<Long> values) {
        return values.stream().mapToLong(Long::longValue).toArray();
    }
}
