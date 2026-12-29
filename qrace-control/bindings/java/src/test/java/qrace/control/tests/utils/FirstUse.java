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

package qrace.control.tests.utils;

import java.util.List;
import java.util.Map;
import qrace.control.Chip;
import qrace.control.Cluster;
import qrace.control.ClusterInstructions;
import qrace.control.DeviceConfig;
import qrace.control.HardwareConfig;
import qrace.control.Operations;
import qrace.control.Outputs;
import qrace.control.ControlException;
import qrace.control.Schedule;
import qrace.control.ScheduleBuilder;
import qrace.control.Sequence;
import qrace.control.SpiRack;
import qrace.control.TimedSchedule;
import qrace.control.Wiring;

/** A program whose first use of the package is the class it is given the name of. */
public final class FirstUse {
    /** The classes a program can start with: any other is given an object of one of them. */
    public static final List<String> CLASSES = List.of(
        "Chip", "Cluster", "ClusterInstructions", "DeviceConfig", "HardwareConfig", "Operations", "Outputs",
        "Schedule", "ScheduleBuilder", "Sequence", "SpiRack", "TimedSchedule", "Wiring");

    private FirstUse() {
    }

    /** Has the class that the one argument names refuse something, for which it needs the library. */
    public static void main(String[] args) {
        try {
            switch (args[0]) {
                case "Chip" -> Chip.fromToml("?");
                case "Cluster" -> Cluster.connect("not an address");
                case "ClusterInstructions" -> ClusterInstructions.fromJson("?");
                case "DeviceConfig" -> DeviceConfig.fromJson("?");
                case "HardwareConfig" -> HardwareConfig.fromJson("?");
                case "Operations" -> Operations.idlePulse(-1);
                case "Outputs" -> Outputs.joinBits(Map.of(), "c");
                case "Schedule" -> Schedule.fromJson("?");
                case "ScheduleBuilder" -> new ScheduleBuilder("never", 0);
                case "Sequence" -> Sequence.fromJson("?");
                case "SpiRack" -> SpiRack.connect("/dev/qrace-control-no-such-port");
                case "TimedSchedule" -> TimedSchedule.fromJson("?");
                case "Wiring" -> Wiring.fromToml("?");
                default -> throw new IllegalArgumentException("no use of " + args[0]);
            }
        } catch (ControlException refusal) {
            return;
        }
        throw new AssertionError(args[0] + " took what is none");
    }
}
