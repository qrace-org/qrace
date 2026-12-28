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

import java.util.Map;
import java.util.Objects;
import rfqontrol.RfqontrolLayer.RfqApi;
import rfqontrol.RfqontrolLayer.RfqScheduleBuilder;

/** Places operations, each against another, and builds a {@link Schedule} of them. */
public final class ScheduleBuilder {
    static {
        NativeLibrary.RFQONTROL.load();
    }

    private final RfqScheduleBuilder handle;
    private int size;

    /** Starts a schedule with no name that is run once. */
    public ScheduleBuilder() {
        this("", 1);
    }

    /** Starts a schedule that is run {@code repetitions} times. */
    public ScheduleBuilder(String name, int repetitions) {
        this(name, repetitions, Map.of(), null);
    }

    /**
     * Starts a schedule with the frequency of each of its clocks, in hertz, by name, and how long it takes, in
     * seconds: as long as its operations if {@code duration} is null.
     */
    public ScheduleBuilder(String name, int repetitions, Map<String, Double> clocks, Double duration) {
        handle = RfqApi.scheduleBuilderNew(Arguments.checkText(name, "name"), repetitions);
        clocks.forEach((clock, frequency) -> RfqApi.scheduleBuilderSetClock(
            handle, Arguments.checkText(clock, "the name of a clock"), frequency));
        if (duration != null) {
            RfqApi.scheduleBuilderSetDuration(handle, duration);
        }
    }

    /** Adds an operation where the one before it ends, and gives the builder. */
    public ScheduleBuilder add(Operation operation) {
        return add(operation, new Placement());
    }

    /** Adds an operation where the placement says, and gives the builder. */
    public ScheduleBuilder add(Operation operation, Placement placement) {
        Objects.requireNonNull(operation, "operation");
        Objects.requireNonNull(placement, "placement");
        RfqApi.scheduleBuilderAdd(
            handle, operation.getHandle(), placement.toLayer(), placement.getLayerConstraints());
        size += 1;
        return this;
    }

    /** Adds a schedule that is done as one operation, where the one before it ends. */
    public ScheduleBuilder add(Schedule schedule) {
        return add(Operations.schedule(schedule));
    }

    /** Adds a schedule that is done as one operation, where the placement says. */
    public ScheduleBuilder add(Schedule schedule, Placement placement) {
        return add(Operations.schedule(schedule), placement);
    }

    /** How many operations were added. */
    public int size() {
        return size;
    }

    /** The schedule of the operations added so far, checked. */
    public Schedule build() {
        return new Schedule(RfqApi.scheduleBuilderBuild(handle));
    }
}
