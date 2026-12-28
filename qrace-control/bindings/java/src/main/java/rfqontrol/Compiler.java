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

import java.util.Objects;
import rfqontrol.RfqontrolLayer.RfqApi;
import rfqontrol.RfqontrolLayer.RfqCompiledInstructions;
import rfqontrol.RfqontrolLayer.RfqConversionOptions;

/** Compiles OpenQASM 3 programs and schedules for Qblox clusters. */
public final class Compiler {
    private Compiler() {
    }

    /** Compiles a program that is run once, and is given no inputs. */
    public static CompiledInstructions compile(String program, DeviceConfig device, HardwareConfig hardware) {
        return compile(program, device, hardware, new CompileOptions());
    }

    /**
     * Compiles a program for a chip and the clusters that are wired to it. What it gives is run with
     * {@link Cluster#run(ClusterInstructions)}.
     */
    public static CompiledInstructions compile(
            String program, DeviceConfig device, HardwareConfig hardware, CompileOptions options) {
        Arguments.checkText(program, "program");
        Objects.requireNonNull(device, "device");
        Objects.requireNonNull(hardware, "hardware");
        Objects.requireNonNull(options, "options");
        try (RfqConversionOptions handle = RfqApi.conversionOptionsNew()) {
            writeOptions(handle, options);
            try (RfqCompiledInstructions compiled = RfqApi.compile(
                    program, device.getHandle(), hardware.getHandle(), options.repetitions(), handle)) {
                return new CompiledInstructions(compiled);
            }
        }
    }

    /** Converts a program that is run once, and is given no inputs. */
    public static Schedule convertToSchedule(String program) {
        return convertToSchedule(program, new CompileOptions(), null);
    }

    /** Converts a program that has no {@code durationof} or {@code stretch} of its gates. */
    public static Schedule convertToSchedule(String program, CompileOptions options) {
        return convertToSchedule(program, options, null);
    }

    /**
     * Converts an OpenQASM 3 program to a schedule of gates, which {@link #compileToDevice} takes.
     *
     * @param program The program.
     * @param options As for {@link #compile(String, DeviceConfig, HardwareConfig, CompileOptions)}: the
     *     schedule is run as many times as its repetitions.
     * @param device The device the program is for, which a {@code durationof} or a {@code stretch} of its
     *     gates needs, or null.
     */
    public static Schedule convertToSchedule(String program, CompileOptions options, DeviceConfig device) {
        Arguments.checkText(program, "program");
        Objects.requireNonNull(options, "options");
        try (RfqConversionOptions handle = RfqApi.conversionOptionsNew()) {
            writeOptions(handle, options);
            if (device != null) {
                RfqApi.conversionOptionsSetDevice(handle, device.getHandle());
            }
            try (Schedule once = new Schedule(RfqApi.convertToSchedule(program, handle))) {
                return once.withRepetitions(options.repetitions());
            }
        }
    }

    /** Compiles a schedule of gates into a timed schedule for a device. */
    public static TimedSchedule compileToDevice(Schedule schedule, DeviceConfig device) {
        Objects.requireNonNull(schedule, "schedule");
        Objects.requireNonNull(device, "device");
        return new TimedSchedule(RfqApi.compileToDevice(schedule.getHandle(), device.getHandle()));
    }

    /**
     * Compiles a timed schedule for the clusters of a hardware configuration, as
     * {@link #compile(String, DeviceConfig, HardwareConfig)} does a program.
     */
    public static CompiledInstructions compileTimedSchedule(TimedSchedule schedule, HardwareConfig hardware) {
        Objects.requireNonNull(schedule, "schedule");
        Objects.requireNonNull(hardware, "hardware");
        try (RfqCompiledInstructions compiled = RfqApi.qbloxCompile(schedule.getHandle(), hardware.getHandle())) {
            return new CompiledInstructions(compiled);
        }
    }

    /** Copies options into the library. */
    static void writeOptions(RfqConversionOptions handle, CompileOptions options) {
        options.inputs().forEach((name, value) -> Input.of(name, value).addTo(handle));
        options.includes().forEach((name, text) -> RfqApi.conversionOptionsAddInclude(handle, name, text));
        if (options.timeStep() != null) {
            RfqApi.conversionOptionsSetTimeStep(handle, options.timeStep());
        }
        if (options.maxOperations() != null) {
            RfqApi.conversionOptionsSetMaxOperations(handle, options.maxOperations());
        }
        if (options.loopStrategy() != null) {
            RfqApi.conversionOptionsSetLoopStrategy(handle, Operations.toNumber(options.loopStrategy()));
        }
    }
}
