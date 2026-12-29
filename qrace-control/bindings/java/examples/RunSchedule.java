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

import java.nio.file.Path;
import java.util.List;
import qrace.control.AcquisitionResult;
import qrace.control.Cluster;
import qrace.control.ClusterInstructions;
import qrace.control.Compiler;
import qrace.control.DeviceConfig;
import qrace.control.HardwareConfig;
import qrace.control.Schedule;
import qrace.control.TimedSchedule;

/**
 * Compiles a schedule for a cluster, runs it and prints what each acquisition measured.
 *
 * <p>The arguments are ADDRESS SCHEDULE HARDWARE [DEVICE]. The schedule is a timed schedule. With a device
 * configuration as a last argument it is a schedule of gates. The files of crates/interface/rust/examples/data
 * are such: schedule.json or gates.json, hardware_config.json and device_config.yaml.
 */
public class RunSchedule {
    public static void main(String[] args) throws Exception {
        if (args.length < 3 || args.length > 4) {
            System.err.println("usage: RunSchedule ADDRESS SCHEDULE HARDWARE [DEVICE]");
            System.exit(1);
        }

        try (var timed = readSchedule(Path.of(args[1]), args.length == 4 ? Path.of(args[3]) : null);
                var hardware = HardwareConfig.fromFile(Path.of(args[2]));
                var compiled = Compiler.compileTimedSchedule(timed, hardware)) {
            if (compiled.clusters().size() != 1) {
                System.err.println("this example runs a schedule that uses exactly one cluster");
                System.exit(1);
            }
            ClusterInstructions instructions = compiled.clusters().values().iterator().next();
            try (var cluster = Cluster.connect(args[0])) {
                cluster.run(instructions).forEach((label, result) -> System.out.println(label + ": " + list(result)));
            }
        }
    }

    /** Reads a timed schedule, or a schedule of gates that is timed for the device of a file. */
    private static TimedSchedule readSchedule(Path schedulePath, Path devicePath) throws Exception {
        if (devicePath == null) {
            return TimedSchedule.fromFile(schedulePath);
        }
        try (var schedule = Schedule.fromFile(schedulePath); var device = DeviceConfig.fromFile(devicePath)) {
            return Compiler.compileToDevice(schedule, device);
        }
    }

    /** The values of a result, whichever kind it is of. */
    private static List<?> list(AcquisitionResult result) {
        return switch (result) {
            case AcquisitionResult.Iq points -> points.values();
            case AcquisitionResult.Thresholded bits -> bits.values();
            case AcquisitionResult.Counts counts -> counts.values();
            case AcquisitionResult.Distribution distribution -> distribution.counts();
            case AcquisitionResult.Times times -> times.values();
            case AcquisitionResult.TimeTraces traces -> traces.values();
        };
    }
}
