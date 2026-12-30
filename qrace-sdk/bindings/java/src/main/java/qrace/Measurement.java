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

import qrace.generated.QraceMeasurement;
import java.util.List;
import java.util.OptionalDouble;

/** What one measurement of a circuit gave, from {@link JobData#measurements}. */
public final class Measurement {
    private final JobData data;
    private final long index;
    private final QraceMeasurement info;

    Measurement(JobData data, long index, QraceMeasurement info) {
        this.data = data;
        this.index = index;
        this.info = info;
    }

    /** The place of the circuit in the job, from 0. */
    public int circuit() {
        return Math.toIntExact(info.circuit());
    }

    /** The number that the backend's owners know the qubit by, as 12 of {@code q12}. */
    public int qubit() {
        return Math.toIntExact(info.qubit());
    }

    /** The bit of the circuit that it was measured into. */
    public int clbit() {
        return Math.toIntExact(info.clbit());
    }

    /** The frequency that the signal is still at, in Hz: at {@link MeasLevel#RAW} only. */
    public OptionalDouble frequency() {
        return keepOfSignal(info.frequency());
    }

    /**
     * The seconds from where the phase of the {@link #frequency} is zero to the first point: at
     * {@link MeasLevel#RAW} only.
     */
    public OptionalDouble start() {
        return keepOfSignal(info.start());
    }

    /**
     * Gives a point for each shot, or only their mean; at {@link MeasLevel#RAW}, the signal at each nanosecond. The
     * data it is from must not be closed.
     */
    public List<Complex> points() {
        return data.readPoints(index);
    }

    private OptionalDouble keepOfSignal(double value) {
        return data.measLevel() == MeasLevel.RAW ? OptionalDouble.of(value) : OptionalDouble.empty();
    }
}
