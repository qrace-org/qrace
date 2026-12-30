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
import qrace.generated.QraceJobData;
import qrace.generated.QraceJobDataInfo;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Objects;

/**
 * All that a job measured, whatever its level: the points of each measurement, or the signal itself. Its memory is
 * given back when it is closed, or some time after nothing uses it any more.
 */
public final class JobData implements AutoCloseable {
    static {
        NativeLibrary.load();
    }

    private final QraceJobData handle;
    private final QraceJobDataInfo info;

    JobData(QraceJobData handle) {
        this.handle = handle;
        info = QraceApi.jobDataGetInfo(handle);
    }

    /** Reads a file that {@link Job#saveData} wrote. */
    public static JobData read(Path path) {
        Objects.requireNonNull(path, "path");
        return new JobData(QraceApi.jobDataRead(path.toString()));
    }

    /** The id of the job. */
    public String jobId() {
        return Objects.requireNonNullElse(info.jobId(), "");
    }

    /** How far the backend was asked to work out what it measured. */
    public MeasLevel measLevel() {
        return MeasLevel.valueOf(info.measLevel().name());
    }

    /** Whether there is a point for each shot or only their mean. */
    public MeasReturnType measReturn() {
        return MeasReturnType.valueOf(info.measReturn().name());
    }

    /** How many times each circuit was run. */
    public long shots() {
        return info.shots();
    }

    /** The measurements of the first circuit in the order they were made, then those of the second. */
    public List<Measurement> measurements() {
        List<Measurement> measurements = new ArrayList<>();
        for (long index = 0; index < info.measurementCount(); index++) {
            measurements.add(new Measurement(this, index, QraceApi.jobDataGetMeasurement(getHandle(), index)));
        }
        return Collections.unmodifiableList(measurements);
    }

    /** Gives the memory of the data back now. */
    @Override
    public void close() {
        handle.close();
    }

    /** Reads the points of the measurement at an index, from 0. */
    List<Complex> readPoints(long measurement) {
        return Complex.read(QraceApi.jobDataGetPoints(getHandle(), measurement));
    }

    private QraceJobData getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the data are closed");
        }
        return handle;
    }
}
