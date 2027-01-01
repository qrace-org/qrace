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
import qrace.generated.QraceCount;
import qrace.generated.QraceCounts;
import qrace.generated.QraceHistogramOptions;
import qrace.generated.QraceHistogramRuns;
import qrace.generated.QraceMeasuredBits;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.SortedMap;
import java.util.TreeMap;

/** What is done with counts, those of a simulation or of a device: a map of keys as {@code 01} and numbers. */
public final class Counts {
    static {
        NativeLibrary.load();
    }

    private Counts() {
    }

    /**
     * Counts what the bits of a circuit were at the end of each shot, where a device ran it. The circuit is the
     * one that ran, as {@link Transpiler#transpile(QuantumCircuit, Target)} gave it.
     *
     * @param circuit The circuit the device ran.
     * @param measured What each bit was measured as, by its name, {@code c[0]}: a 0 or a 1 for every measurement
     *     into it, shot by shot, as qrace-control gives it.
     */
    public static SortedMap<String, Long> fromShots(QuantumCircuit circuit, Map<String, double[]> measured) {
        Objects.requireNonNull(circuit, "circuit");
        Objects.requireNonNull(measured, "measured");
        try (QraceMeasuredBits bits = QraceApi.measuredBitsNew()) {
            measured.forEach((name, values) -> QraceApi.measuredBitsSet(
                bits,
                Arguments.checkText(name, "measured"),
                Objects.requireNonNull(values, "measured")));
            try (QraceCounts counts = QraceApi.getCountsOfShots(circuit.getHandle(), bits)) {
                return read(counts);
            }
        }
    }

    /**
     * Gives the mean of an observable over the shots that were counted. The observable is of {@code I} and
     * {@code Z} only: a count says nothing of an X or a Y.
     */
    public static double getExpectationValue(Map<String, Long> counts, SparsePauliOp observable) {
        Objects.requireNonNull(observable, "observable");
        try (QraceCounts handle = write(counts)) {
            return QraceApi.getExpectationValueOfCounts(handle, observable.getHandle());
        }
    }

    /** Draws counts as the text of an SVG chart: a bar for each key, as high as its count. */
    public static String drawHistogramSvg(Map<String, Long> counts) {
        return drawHistogramSvg(counts, new HistogramOptions());
    }

    /** Draws counts as the text of an SVG chart: a bar for each key, as high as its count. */
    public static String drawHistogramSvg(Map<String, Long> counts, HistogramOptions options) {
        try (QraceCounts handle = write(counts); QraceHistogramOptions handleOfOptions = write(options)) {
            return QraceApi.drawHistogramSvg(handle, handleOfOptions);
        }
    }

    /**
     * Draws the counts of 1 to 4 runs as one SVG chart, to compare them: each key has a bar of each run.
     */
    public static String drawHistogramOfRunsSvg(List<NamedCounts> runs) {
        return drawHistogramOfRunsSvg(runs, new HistogramOptions());
    }

    /**
     * Draws the counts of 1 to 4 runs as one SVG chart, to compare them: each key has a bar of each run.
     */
    public static String drawHistogramOfRunsSvg(List<NamedCounts> runs, HistogramOptions options) {
        Objects.requireNonNull(runs, "runs");
        try (QraceHistogramRuns handle = QraceApi.histogramRunsNew();
            QraceHistogramOptions handleOfOptions = write(options)) {
            for (NamedCounts run : runs) {
                try (QraceCounts counts = write(run.counts())) {
                    QraceApi.histogramRunsAdd(handle, Arguments.checkText(run.name(), "name"), counts);
                }
            }
            return QraceApi.drawHistogramOfRunsSvg(handle, handleOfOptions);
        }
    }

    /** Copies counts out of the library, in the order of their keys. */
    static SortedMap<String, Long> read(QraceCounts handle) {
        SortedMap<String, Long> counts = new TreeMap<>();
        long keyCount = QraceApi.countsGetCount(handle);
        for (long index = 0; index < keyCount; index++) {
            QraceCount entry = QraceApi.countsGet(handle, index);
            counts.put(entry.key(), entry.count());
        }
        return Collections.unmodifiableSortedMap(counts);
    }

    /** Copies counts into the library, for the caller to close. */
    private static QraceCounts write(Map<String, Long> counts) {
        Objects.requireNonNull(counts, "counts");
        String[] keys = new String[counts.size()];
        long[] values = new long[counts.size()];
        int length = 0;
        for (Map.Entry<String, Long> entry : counts.entrySet()) {
            String key = Arguments.checkText(entry.getKey(), "counts");
            long count = Objects.requireNonNull(entry.getValue(), "counts");
            if (count < 0) {
                throw new IllegalArgumentException(
                    "counts has " + count + " in it: the count of '" + key + "' is a number from 0");
            }
            keys[length] = key;
            values[length++] = count;
        }
        return QraceApi.countsFromList(keys, values);
    }

    /** Copies options into the library, for the caller to close. */
    private static QraceHistogramOptions write(HistogramOptions options) {
        Objects.requireNonNull(options, "options");
        QraceHistogramOptions handle = QraceApi.histogramOptionsNew();
        try {
            if (options.scale() != null) {
                QraceApi.histogramOptionsSetScale(handle, options.scale());
            }
            if (options.theme() != null) {
                QraceApi.histogramOptionsSetTheme(handle, options.theme().nativeTheme);
            }
            if (options.shouldShowProbabilities() != null) {
                QraceApi.histogramOptionsSetShouldShowProbabilities(handle, options.shouldShowProbabilities());
            }
            return handle;
        } catch (RuntimeException refusal) {
            handle.close();
            throw refusal;
        }
    }
}
