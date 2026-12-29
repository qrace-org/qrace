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

/**
 * What one acquisition measured. Which of the records below it is says what its values are. A value nothing
 * was acquired for is {@code NaN}.
 */
public sealed interface AcquisitionResult {
    /** How the acquisition was made. */
    AcquisitionProtocol protocol();

    /** What repeating the program did to it. */
    BinMode binMode();

    /** How many repetitions the values hold: 1 if they were averaged into one. */
    int repetitions();

    /**
     * A 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged.
     *
     * @param protocol How the acquisition was made.
     * @param binMode What repeating the program did to it.
     * @param repetitions How many repetitions the values hold: 1 if they were averaged into one.
     * @param values The values, one repetition after the other.
     */
    record Thresholded(AcquisitionProtocol protocol, BinMode binMode, int repetitions, List<Double> values)
            implements AcquisitionResult {
    }

    /**
     * Points of the IQ plane.
     *
     * @param protocol How the acquisition was made.
     * @param binMode What repeating the program did to it.
     * @param repetitions How many repetitions the values hold: 1 if they were averaged into one.
     * @param values The points, one repetition after the other.
     */
    record Iq(AcquisitionProtocol protocol, BinMode binMode, int repetitions, List<Complex> values)
            implements AcquisitionResult {
    }

    /**
     * Counts of triggers.
     *
     * @param protocol How the acquisition was made.
     * @param binMode What repeating the program did to it.
     * @param repetitions How many repetitions the values hold: 1 if they were averaged into one.
     * @param values The counts, one repetition after the other.
     */
    record Counts(AcquisitionProtocol protocol, BinMode binMode, int repetitions, List<Double> values)
            implements AcquisitionResult {
    }

    /**
     * How many repetitions had each count of triggers.
     *
     * @param protocol How the acquisition was made.
     * @param binMode What repeating the program did to it.
     * @param repetitions How many repetitions the values hold: 1 if they were averaged into one.
     * @param counts Each count of triggers there was.
     * @param occurrences How many repetitions had each of them.
     */
    record Distribution(AcquisitionProtocol protocol, BinMode binMode, int repetitions, List<Long> counts,
            List<Long> occurrences) implements AcquisitionResult {
    }

    /**
     * Times of triggers, in nanoseconds.
     *
     * @param protocol How the acquisition was made.
     * @param binMode What repeating the program did to it.
     * @param repetitions How many repetitions the values hold: 1 if they were averaged into one.
     * @param values The times, one repetition after the other.
     */
    record Times(AcquisitionProtocol protocol, BinMode binMode, int repetitions, List<Double> values)
            implements AcquisitionResult {
    }

    /**
     * The times of the triggers of each window, in nanoseconds.
     *
     * @param protocol How the acquisition was made.
     * @param binMode What repeating the program did to it.
     * @param repetitions How many repetitions the values hold: 1 if they were averaged into one.
     * @param values The times of each window.
     */
    record TimeTraces(AcquisitionProtocol protocol, BinMode binMode, int repetitions, List<List<Double>> values)
            implements AcquisitionResult {
    }
}
