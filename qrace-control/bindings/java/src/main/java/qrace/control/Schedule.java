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

import java.io.IOException;
import java.nio.file.Path;
import qrace.control.QraceControlLayer.QraceControlApi;
import qrace.control.QraceControlLayer.QraceControlFormat;
import qrace.control.QraceControlLayer.QraceControlSchedule;

/** A schedule of gates and pulse-level operations: what a {@link ScheduleBuilder} builds, or what is read. */
public final class Schedule implements AutoCloseable {
    static {
        NativeLibrary.QRACE_CONTROL.load();
    }

    private final QraceControlSchedule handle;

    Schedule(QraceControlSchedule handle) {
        this.handle = handle;
    }

    /** Reads a file by the end of its name: {@code .json}, {@code .yaml} or {@code .yml}. */
    public static Schedule fromFile(Path path) throws IOException {
        Document document = Document.readFile(path);
        return new Schedule(QraceControlApi.scheduleRead(document.text(), QraceControlFormat.valueOf(document.format())));
    }

    /** Reads the text of a JSON file. */
    public static Schedule fromJson(String text) {
        return new Schedule(QraceControlApi.scheduleRead(Arguments.checkText(text, "text"), QraceControlFormat.JSON));
    }

    /** Gives it as the text of JSON. */
    public String toJson() {
        return QraceControlApi.scheduleToJson(getHandle());
    }

    /** A copy that is run {@code repetitions} times. */
    public Schedule withRepetitions(int repetitions) {
        return new Schedule(QraceControlApi.scheduleWithRepetitions(getHandle(), repetitions));
    }

    /** Gives the memory of the schedule back now. */
    @Override
    public void close() {
        handle.close();
    }

    QraceControlSchedule getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the schedule is closed");
        }
        return handle;
    }
}
