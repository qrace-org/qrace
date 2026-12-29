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
import qrace.control.QraceControlLayer.QraceControlTimedSchedule;

/** A schedule compiled for a device: its pulses and acquisitions, each at its time. */
public final class TimedSchedule implements AutoCloseable {
    static {
        NativeLibrary.QRACE_CONTROL.load();
    }

    private final QraceControlTimedSchedule handle;

    TimedSchedule(QraceControlTimedSchedule handle) {
        this.handle = handle;
    }

    /** Reads a file by the end of its name: {@code .json}, {@code .yaml} or {@code .yml}. */
    public static TimedSchedule fromFile(Path path) throws IOException {
        Document document = Document.readFile(path);
        return new TimedSchedule(QraceControlApi.timedScheduleRead(document.text(), QraceControlFormat.valueOf(document.format())));
    }

    /** Reads the text of a JSON file. */
    public static TimedSchedule fromJson(String text) {
        return new TimedSchedule(QraceControlApi.timedScheduleRead(Arguments.checkText(text, "text"), QraceControlFormat.JSON));
    }

    /** Gives it as the text of JSON. */
    public String toJson() {
        return QraceControlApi.timedScheduleToJson(getHandle());
    }

    /** Gives the memory of the timed schedule back now. */
    @Override
    public void close() {
        handle.close();
    }

    QraceControlTimedSchedule getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the timed schedule is closed");
        }
        return handle;
    }
}
