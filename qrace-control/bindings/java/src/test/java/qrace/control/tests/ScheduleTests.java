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

package qrace.control.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.util.List;
import java.util.Map;
import java.util.function.Supplier;
import java.util.regex.Pattern;
import org.junit.jupiter.api.Test;
import qrace.control.AcquisitionResult;
import qrace.control.Cluster;
import qrace.control.CompileOptions;
import qrace.control.CompiledInstructions;
import qrace.control.Complex;
import qrace.control.Compiler;
import qrace.control.DeviceConfig;
import qrace.control.ErrorKind;
import qrace.control.HardwareConfig;
import qrace.control.Operation;
import qrace.control.Operations;
import qrace.control.Operations.LoopStrategy;
import qrace.control.Placement;
import qrace.control.ReferencePoint;
import qrace.control.ControlException;
import qrace.control.Schedule;
import qrace.control.ScheduleBuilder;
import qrace.control.TimedSchedule;
import qrace.control.TimingConstraint;
import qrace.control.tests.utils.Emulator;

/** Schedules built in code, compiled for a device and run, mirroring those of the Python package. */
class ScheduleTests {
    private static final Pattern TIME = Pattern.compile("\"time\":\\s*([0-9.eE+-]+)");
    private static final Pattern GATE_X = Pattern.compile("\"name\":\\s*\"X\"");

    @Test
    void a_schedule_built_in_code_is_the_one_read_from_json() throws IOException {
        ScheduleBuilder builder = new ScheduleBuilder("superpose and read out q0", 1024)
            .add(Operations.reset(List.of("q0")))
            .add(Operations.h(List.of("q0")))
            .add(Operations.rz(90, "q0"))
            .add(Operations.x90("q0"))
            .add(Operations.measure(List.of("q0"), "q0", null, null, null, null));

        try (Schedule built = builder.build(); Schedule read = Schedule.fromFile(Emulator.getDataPath("gates.json"))) {
            assertEquals(read.toJson(), built.toJson());
            assertEquals(5, builder.size());
            assertEquals(built.toJson(), Schedule.fromJson(built.toJson()).toJson());
        }
    }

    @Test
    void operations_are_placed_against_each_other() throws IOException {
        ScheduleBuilder builder = new ScheduleBuilder("placed", 2, Map.of("q0.01", 5.1e9), null);
        builder.add(makePulse(), new Placement().withLabel("first"));
        builder.add(makePulse(), new Placement().withRefOp("first").withRefPt(ReferencePoint.START)
            .withRefPtNew(ReferencePoint.CENTER).withRelTime(100e-9));
        TimingConstraint constraint = new TimingConstraint().withRefSchedulable("first").withRelTime(1e-6);
        builder.add(makePulse(), new Placement().withTimingConstraints(List.of(constraint)));

        try (DeviceConfig device = readDevice();
                Schedule schedule = builder.build();
                TimedSchedule timed = Compiler.compileToDevice(schedule, device)) {
            List<Long> times = TIME.matcher(timed.toJson()).results()
                .map(time -> Math.round(Double.parseDouble(time.group(1)) * 1e9))
                .toList();
            assertEquals(List.of(0L, 90L, 1020L), times);
            assertTrue(timed.toJson().contains("\"repetitions\":2"), timed.toJson());
            assertEquals(timed.toJson(), TimedSchedule.fromJson(timed.toJson()).toJson());
        }
    }

    @Test
    void a_schedule_runs_on_a_cluster() throws IOException {
        ScheduleBuilder builder = new ScheduleBuilder("run", 4)
            .add(Operations.reset(List.of("q0")))
            .add(Operations.x("q0"))
            .add(Operations.measure(List.of("q0"), null, null, false, null, null));

        try (DeviceConfig device = readDevice();
                HardwareConfig hardware = HardwareConfig.fromFile(Emulator.getDataPath("hardware_config.json"));
                Schedule schedule = builder.build();
                TimedSchedule timed = Compiler.compileToDevice(schedule, device);
                CompiledInstructions compiled = Compiler.compileTimedSchedule(timed, hardware);
                Emulator emulator = Emulator.startCluster("2=qcm-rf", "4=qrm-rf");
                Cluster cluster = Cluster.connect(emulator.address())) {
            Map<String, AcquisitionResult> results = cluster.run(compiled.clusters().get("cluster0"));

            assertEquals(List.of("0"), List.copyOf(results.keySet()));
            assertEquals(4, results.get("0").repetitions());
        }
    }

    @Test
    void a_program_converted_to_a_schedule_compiles_as_the_program_does() throws IOException {
        String program = "qubit q; bit c; reset q; x q; c = measure q;";

        try (DeviceConfig device = readDevice();
                HardwareConfig hardware = HardwareConfig.fromFile(Emulator.getDataPath("hardware_config.json"));
                Schedule schedule = Compiler.convertToSchedule(program);
                TimedSchedule timed = Compiler.compileToDevice(schedule, device);
                CompiledInstructions compiled = Compiler.compileTimedSchedule(timed, hardware);
                CompiledInstructions direct = Compiler.compile(program, device, hardware)) {
            assertEquals(direct.clusters().get("cluster0").toJson(), compiled.clusters().get("cluster0").toJson());
        }
    }

    @Test
    void a_program_is_converted_with_its_inputs_its_time_step_its_repetitions_and_its_device() throws IOException {
        String stepped = "input angle theta; qubit q; delay[25dt] q; rx(theta) q;";
        String timed = "qubit q; delay[durationof({ x q; })] q;";
        CompileOptions options = new CompileOptions().withInput("theta", 0.5).withTimeStep(4e-9);

        try (DeviceConfig device = readDevice();
                Schedule schedule = Compiler.convertToSchedule(stepped, options.withRepetitions(5));
                Schedule written = Compiler.convertToSchedule("qubit q; delay[100ns] q; rx(0.5) q;");
                Schedule fiveTimes = written.withRepetitions(5);
                Schedule forDevice = Compiler.convertToSchedule(timed, new CompileOptions(), device)) {
            assertEquals(fiveTimes.toJson(), schedule.toJson());
            assertTrue(written.toJson().contains("\"repetitions\":1"), written.toJson());
            assertTrue(forDevice.toJson().contains("IdlePulse"), forDevice.toJson());
            ControlException refusal =
                assertThrows(ControlException.class, () -> Compiler.convertToSchedule(timed));
            assertEquals(ErrorKind.UNSUPPORTED, refusal.getKind());
            assertTrue(refusal.getMessage().contains("without the device"), refusal.getMessage());
            assertThrows(NullPointerException.class, () -> Compiler.convertToSchedule(null));
            assertThrows(NullPointerException.class, () -> Compiler.convertToSchedule(timed, null));
        }
    }

    @Test
    void a_sweep_is_a_loop_unless_loops_are_written_out() throws IOException {
        String program = "qubit q; for int i in [0:3] { delay[i * 20ns + 40ns] q; x q; }";
        CompileOptions inLoops = new CompileOptions().withLoopStrategy(LoopStrategy.REALTIME);
        CompileOptions writtenOut = new CompileOptions().withLoopStrategy(LoopStrategy.UNROLLED);

        try (Schedule looped = Compiler.convertToSchedule(program);
                Schedule realtime = Compiler.convertToSchedule(program, inLoops);
                Schedule written = Compiler.convertToSchedule(program, writtenOut);
                DeviceConfig device = readDevice();
                HardwareConfig hardware = HardwareConfig.fromFile(Emulator.getDataPath("hardware_config.json"));
                CompiledInstructions stepped = Compiler.compile(program, device, hardware);
                CompiledInstructions unrolled = Compiler.compile(program, device, hardware, writtenOut)) {
            assertEquals(1, GATE_X.matcher(looped.toJson()).results().count());
            assertTrue(looped.toJson().contains("LoopOperation"), looped.toJson());
            assertEquals(4, GATE_X.matcher(written.toJson()).results().count());
            assertFalse(written.toJson().contains("LoopOperation"), written.toJson());
            assertEquals(looped.toJson(), realtime.toJson());
            assertNotEquals(stepped.clusters().get("cluster0").toJson(), unrolled.clusters().get("cluster0").toJson());
        }
    }

    @Test
    void a_schedule_is_given_its_repetitions_without_changing_it() throws IOException {
        try (DeviceConfig device = readDevice();
                Schedule schedule = new ScheduleBuilder("once", 5).add(Operations.x("q0")).build();
                Schedule repeated = schedule.withRepetitions(7);
                TimedSchedule timed = Compiler.compileToDevice(repeated, device)) {
            assertTrue(schedule.toJson().contains("\"repetitions\":5"), schedule.toJson());
            assertTrue(repeated.toJson().contains("\"repetitions\":7"), repeated.toJson());
            assertTrue(timed.toJson().contains("\"repetitions\":7"), timed.toJson());
            assertInvalid(() -> schedule.withRepetitions(0), "repetitions");
            assertThrows(IllegalArgumentException.class, () -> schedule.withRepetitions(-1));
        }
    }

    @Test
    void what_the_library_refuses_is_invalid_input() {
        ScheduleBuilder builder = new ScheduleBuilder();

        assertInvalid(() -> Operations.idlePulse(-1e-9), "zero or more");
        assertInvalid(() -> Operations.cz("q0", "q0"), "'q0' twice");
        assertInvalid(() -> Operations.measure(List.of()), "no qubits");
        assertInvalid(() -> Operations.loopOperation(makePulse(), 0), "at least once");
        assertInvalid(() -> new ScheduleBuilder("never", 0), "at least once");
        assertInvalid(() -> builder.add(makePulse(), new Placement().withRefOp("later")).build(), "'later'");
        assertInvalid(
            () -> Schedule.fromJson("{\"name\": \"test\", \"operations\": [{\"name\": \"X\", \"qubit\": \"\"}]}"),
            "empty name");
    }

    @Test
    void what_is_no_argument_is_refused_before_the_library_sees_it() {
        ScheduleBuilder builder = new ScheduleBuilder();
        Map<String, Object> listed = Map.of("amp180", List.of(1));

        assertThrows(NullPointerException.class, () -> builder.add((Operation) null));
        assertThrows(NullPointerException.class, () -> builder.add(makePulse(), null));
        assertThrows(NullPointerException.class, () -> Operations.x(null));
        IllegalArgumentException refusal =
            assertThrows(IllegalArgumentException.class, () -> Operations.rxy(90, 0, "q0", listed));
        assertTrue(refusal.getMessage().contains("the override 'amp180'"), refusal.getMessage());
        assertThrows(IllegalArgumentException.class, () -> Operations.loopOperation(makePulse(), -1));
        List<Runnable> cutOff = List.of(
            () -> Operations.x("q0\0junk"),
            () -> Operations.measure(List.of("q0\0junk")),
            () -> Operations.squarePulse(0.5, 20e-9, "q0:mw\0junk"),
            () -> Operations.rxy(90, 0, "q0", Map.of("mode", "x\0junk")),
            () -> Operations.setClockPhaseByReadings("q0.01", 0, Map.of("a\0junk", 1.0)),
            () -> Operations.conditionalOperation(makePulse(), "c\0junk"),
            () -> new Placement().withLabel("first\0junk"),
            () -> new TimingConstraint().withRefSchedulable("first\0junk"),
            () -> new ScheduleBuilder("placed\0junk", 1),
            () -> new ScheduleBuilder("placed", 1, Map.of("q0.01\0junk", 5.1e9), null));
        cutOff.forEach(call -> assertThrows(IllegalArgumentException.class, call::run));
        assertThrows(IllegalArgumentException.class, () -> new ScheduleBuilder("never", -1));
        assertEquals(0, builder.size());
    }

    @Test
    void a_closed_schedule_is_refused() {
        Schedule schedule = new ScheduleBuilder().add(makePulse()).build();
        schedule.close();
        schedule.close();

        assertThrows(IllegalStateException.class, schedule::toJson);
        assertThrows(IllegalStateException.class, () -> new ScheduleBuilder().add(schedule));
    }

    @Test
    void a_program_is_inspected_without_converting_it() {
        String program = "qubit[100] q;\ninclude \"mine.inc\";\ndefcal measure $3 -> bit { }";

        String summary = Compiler.inspectProgram(program, Map.of("mine.inc", "creg e[4]; x $9;"));

        assertEquals("""
            {"qubit_registers":[{"name":"q","size":100,"is_global":true}],\
            "bit_registers":[{"name":"e","size":4,"is_global":true}],"highest_hardware_qubit":9,\
            "calibrations":[{"name":"measure","qubits":["$3"],"argument_count":0,"has_result":true}],\
            "externs":[],"frames":[]}""", summary);
        assertInvalid(() -> Compiler.inspectProgram("qubit["), "");
    }

    private static Operation makePulse() {
        return Operations.squarePulse(new Complex(0.5, 0), 20e-9, "q0:mw", "q0.01", null);
    }

    private static DeviceConfig readDevice() throws IOException {
        return DeviceConfig.fromFile(Emulator.getDataPath("device_config.yaml"));
    }

    /** Checks that a call is refused by the library as invalid input, with a message that has a text in it. */
    private static void assertInvalid(Supplier<?> call, String text) {
        ControlException refusal = assertThrows(ControlException.class, call::get);
        assertEquals(ErrorKind.INVALID_INPUT, refusal.getKind());
        assertTrue(refusal.getMessage().contains(text), refusal.getMessage());
    }
}
