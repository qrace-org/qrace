// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

package rfqontrol;

import java.io.IOException;
import java.nio.file.Path;
import rfqontrol.RfqontrolLayer.RfqApi;
import rfqontrol.RfqontrolLayer.RfqFormat;
import rfqontrol.RfqontrolLayer.RfqSchedule;

/** A schedule of gates and pulse-level operations: what a {@link ScheduleBuilder} builds, or what is read. */
public final class Schedule implements AutoCloseable {
    static {
        NativeLibrary.RFQONTROL.load();
    }

    private final RfqSchedule handle;

    Schedule(RfqSchedule handle) {
        this.handle = handle;
    }

    /** Reads a file by the end of its name: {@code .json}, {@code .yaml} or {@code .yml}. */
    public static Schedule fromFile(Path path) throws IOException {
        Document document = Document.readFile(path);
        return new Schedule(RfqApi.scheduleRead(document.text(), RfqFormat.valueOf(document.format())));
    }

    /** Reads the text of a JSON file. */
    public static Schedule fromJson(String text) {
        return new Schedule(RfqApi.scheduleRead(Arguments.checkText(text, "text"), RfqFormat.JSON));
    }

    /** Gives it as the text of JSON. */
    public String toJson() {
        return RfqApi.scheduleToJson(getHandle());
    }

    /** A copy that is run {@code repetitions} times. */
    public Schedule withRepetitions(int repetitions) {
        return new Schedule(RfqApi.scheduleWithRepetitions(getHandle(), repetitions));
    }

    /** Gives the memory of the schedule back now. */
    @Override
    public void close() {
        handle.close();
    }

    RfqSchedule getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the schedule is closed");
        }
        return handle;
    }
}
