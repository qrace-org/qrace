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

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.List;
import java.util.stream.Stream;
import org.junit.jupiter.api.Test;
import qrace.control.QraceControlLayer.QraceControlAcquisitionProtocol;
import qrace.control.QraceControlLayer.QraceControlAcquisitionResult;
import qrace.control.QraceControlLayer.QraceControlBinMode;
import qrace.control.QraceControlLayer.QraceControlValuesKind;
import qrace.control.QraceTwinLayer.QraceTwinModuleType;

/** What the package makes of the values of the library, for those that no program here measures. */
class ResultReaderTests {
    private static final AcquisitionProtocol PROTOCOL = AcquisitionProtocol.TIMETAG;
    private static final double[] NO_VALUES = {};
    private static final long[] NO_NUMBERS = {};

    @Test
    void a_value_of_an_enum_is_named_as_that_of_the_library() {
        assertEquals(getNames(QraceControlAcquisitionProtocol.values()), getNames(AcquisitionProtocol.values()));
        assertEquals(getNames(QraceControlBinMode.values()), getNames(BinMode.values()));
        assertEquals(getNames(QraceTwinModuleType.values()), getNames(ModuleType.values()));
    }

    @Test
    void times_of_all_windows_are_cut_where_each_window_ends() {
        double[] times = {1, 2, 3};
        long[] ends = {2, 2, 3};

        assertEquals(
            new AcquisitionResult.TimeTraces(
                PROTOCOL, BinMode.APPEND, 1, List.of(List.of(1.0, 2.0), List.of(), List.of(3.0))),
            read(QraceControlValuesKind.TIME_TRACES, times, NO_NUMBERS, NO_NUMBERS, ends));
    }

    @Test
    void counts_and_times_are_as_the_library_gives_them() {
        assertEquals(
            new AcquisitionResult.Counts(PROTOCOL, BinMode.APPEND, 1, List.of(3.0, 4.0)),
            read(QraceControlValuesKind.COUNTS, new double[] {3, 4}, NO_NUMBERS, NO_NUMBERS, NO_NUMBERS));
        assertEquals(
            new AcquisitionResult.Times(PROTOCOL, BinMode.APPEND, 1, List.of(1.5)),
            read(QraceControlValuesKind.TIMES, new double[] {1.5}, NO_NUMBERS, NO_NUMBERS, NO_NUMBERS));
        assertEquals(
            new AcquisitionResult.Distribution(PROTOCOL, BinMode.APPEND, 1, List.of(0L, 2L), List.of(7L, 1L)),
            read(QraceControlValuesKind.DISTRIBUTION, NO_VALUES, new long[] {0, 2}, new long[] {7, 1}, NO_NUMBERS));
    }

    private static AcquisitionResult read(
            QraceControlValuesKind kind, double[] values, long[] counts, long[] occurrences, long[] traceEnds) {
        return ResultReader.read(new QraceControlAcquisitionResult(
            "c", QraceControlAcquisitionProtocol.TIMETAG, QraceControlBinMode.APPEND, 1, kind, values, NO_VALUES, counts, occurrences,
            traceEnds));
    }

    private static List<String> getNames(Enum<?>[] values) {
        return Stream.of(values).map(Enum::name).toList();
    }
}
