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

import java.io.IOException;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.BiFunction;
import java.util.function.Function;
import org.junit.jupiter.api.Test;
import qrace.control.Complex;
import qrace.control.Operation;
import qrace.control.Operations;
import qrace.control.Operations.Interpolation;
import qrace.control.Operations.LoopStrategy;
import qrace.control.Operations.TimeRef;
import qrace.control.Operations.TimeSource;
import qrace.control.Operations.TriggerCondition;
import qrace.control.Operations.TriggerOperator;
import qrace.control.Placement;
import qrace.control.ReferencePoint;
import qrace.control.Schedule;
import qrace.control.ScheduleBuilder;
import qrace.control.TimingConstraint;
import qrace.control.tests.utils.Repository;

/**
 * A schedule of every operation is the one Python builds: {@code test_golden_schedules.py} of the Python
 * package writes the fixtures.
 */
class GoldenScheduleTests {
    private static final Map<String, Object> OVERRIDES = Map.of("amp180", 0.4);
    private static final String PORT = "q0:res";
    private static final String CLOCK = "q0.ro";
    private static final String DIGITAL = "q0:switch";

    @Test
    void every_operation_with_what_it_requires_is_the_one_in_the_fixture() throws IOException {
        assertEquals(readFixture("operations_required.json"), buildRequired().toJson());
    }

    @Test
    void every_operation_with_every_argument_is_the_one_in_the_fixture() throws IOException {
        assertEquals(readFixture("operations_full.json"), buildFull().toJson());
    }

    private static String readFixture(String name) throws IOException {
        try (Schedule fixture = Schedule.fromFile(Repository.getPath("bindings/fixtures").resolve(name))) {
            return fixture.toJson();
        }
    }

    /** Every operation, with only the arguments it requires. */
    private static Schedule buildRequired() {
        Operation pulse = Operations.squarePulse(0.5, 2e-8, "q0:mw");
        Map<String, Double> readings = Map.of("a", 2.0);
        List<Operation> all = new ArrayList<>(List.of(
            Operations.x("q0"),
            Operations.y("q0"),
            Operations.x90("q0"),
            Operations.y90("q0"),
            Operations.z("q0"),
            Operations.z90("q0"),
            Operations.s("q0"),
            Operations.sDagger("q0"),
            Operations.t("q0"),
            Operations.tDagger("q0"),
            Operations.h(List.of("q0")),
            Operations.reset(List.of("q0", "q1")),
            Operations.cz("q0", "q1"),
            Operations.cnot("q0", "q1"),
            Operations.rxy(90, 30, "q0"),
            Operations.rz(90, "q0"),
            Operations.measure(List.of("q0")),
            Operations.conditionalReset("q0"),
            Operations.idlePulse(1e-9),
            pulse,
            Operations.dragPulse(0.5, 0.1, 2e-8, PORT, CLOCK),
            Operations.gaussPulse(0.5, 2e-8, "q0:mw"),
            Operations.rampPulse(0.5, 2e-8, "q0:mw"),
            Operations.softSquarePulse(0.5, 2e-8, "q0:mw"),
            Operations.numericalPulse(List.of(new Complex(0, 0), new Complex(0, 1)), List.of(0.0, 1e-9), "q0:mw"),
            Operations.voltageOffset(0.1, 0.2, "q0:mw"),
            Operations.shiftClockPhase(90, CLOCK),
            Operations.setClockPhase(90, CLOCK),
            Operations.resetClockPhase(CLOCK),
            Operations.setClockFrequency(CLOCK),
            Operations.readClockPhase(CLOCK, "a"),
            Operations.shiftClockPhaseByReadings(CLOCK, 1, readings),
            Operations.setClockPhaseByReadings(CLOCK, 1, readings),
            Operations.stretchDelay(1e-9, readings),
            Operations.synchronize(),
            Operations.iqIntegration(PORT, CLOCK, "iq"),
            Operations.thresholdedIqIntegration(PORT, CLOCK, 1e-6, "thresholded"),
            Operations.trace(1e-6, PORT, CLOCK, "trace"),
            Operations.triggerCount(PORT, CLOCK, 1e-6, "count"),
            Operations.triggerCountDistribution(PORT, CLOCK, 1e-6, "distribution"),
            Operations.thresholdedTriggerCount(PORT, CLOCK, 1e-6, 2, "many"),
            Operations.timetag(1e-6, DIGITAL, "tag"),
            Operations.timetagTrace(1e-6, DIGITAL, "tags"),
            Operations.markerPulse(1e-6, DIGITAL),
            Operations.timestamp(DIGITAL),
            Operations.loopOperation(pulse, 3),
            Operations.loopOperation(Operations.steppedOperation(pulse, 0.05), 2),
            Operations.conditionalOperation(pulse, "m0")));
        ScheduleBuilder builder = new ScheduleBuilder();
        all.forEach(builder::add);
        try (Schedule inner = new ScheduleBuilder().add(pulse).build()) {
            return builder.add(inner).build();
        }
    }

    /** Every operation, with every argument given, none its default. */
    private static Schedule buildFull() {
        Operation pulse = Operations.squarePulse(new Complex(0.1, 0.2), 2e-8, "q0:mw", "q0.01", 45.0);
        // Only the amplitude of a real pulse steps.
        Operation real = Operations.squarePulse(new Complex(0.1, 0), 2e-8, "q0:mw", "q0.01", 45.0);
        Map<String, Double> readings = new LinkedHashMap<>();
        readings.put("a", 2.0);
        readings.put("b", 3.0);
        Map<String, Object> measureOverrides = new LinkedHashMap<>();
        measureOverrides.put("reset_clock_phase", false);
        measureOverrides.put("acq_weight_type", "SSB");
        List<Operation> all = new ArrayList<>();
        List<BiFunction<String, Map<String, Object>, Operation>> oneQubitGates = List.of(
            Operations::x, Operations::y, Operations::x90, Operations::y90, Operations::z, Operations::z90,
            Operations::s, Operations::sDagger, Operations::t, Operations::tDagger);
        oneQubitGates.forEach(gate -> all.add(gate.apply("q0", OVERRIDES)));
        all.addAll(List.of(
            Operations.h(List.of("q0"), OVERRIDES),
            Operations.reset(List.of("q0", "q1"), OVERRIDES),
            Operations.cz("q0", "q1", OVERRIDES),
            Operations.cnot("q0", "q1", OVERRIDES),
            Operations.rxy(90, 30, "q0", OVERRIDES),
            Operations.rz(90, "q0", OVERRIDES),
            Operations.measure(
                List.of("q0", "q1"), "measured", "ThresholdedIQIntegration", false, "m0", measureOverrides),
            Operations.conditionalReset("q0", "reset", false),
            Operations.idlePulse(1e-9),
            pulse,
            Operations.dragPulse(0.7, 0.1, 4e-8, "q0:mw", "q0.01", 4e-9, 45.0),
            Operations.gaussPulse(0.7, 4e-8, "q0:mw", "q0.01", 4e-9, 45.0),
            Operations.rampPulse(0.7, 4e-8, "q0:mw", "q0.01", 45.0),
            Operations.softSquarePulse(0.7, 4e-8, "q0:mw", "q0.01", 45.0),
            Operations.numericalPulse(
                List.of(new Complex(0, 0), new Complex(0, 1)), List.of(0.0, 1e-9), "q0:mw", "q0.01",
                new Complex(0.7, 0), Interpolation.CUBIC, 45.0),
            Operations.voltageOffset(0.1, 0.2, "q0:mw", "q0.01"),
            Operations.shiftClockPhase(90, CLOCK),
            Operations.setClockPhase(90, CLOCK),
            Operations.resetClockPhase(CLOCK),
            Operations.setClockFrequency(CLOCK, 7e9),
            Operations.readClockPhase(CLOCK, "a"),
            Operations.shiftClockPhaseByReadings(CLOCK, 1, readings),
            Operations.setClockPhaseByReadings(CLOCK, 1, readings),
            Operations.stretchDelay(1e-9, readings),
            Operations.synchronize(),
            Operations.iqIntegration(PORT, CLOCK, 1e-6, "iq", List.of(0.5, 1.0), List.of(0.25, 0.75), false),
            Operations.thresholdedIqIntegration(PORT, CLOCK, 1e-6, "thresholded", 30.0, 0.5, false, "m1"),
            Operations.trace(1e-6, PORT, CLOCK, "trace"),
            Operations.triggerCount(PORT, CLOCK, 1e-6, "count", false, 1e-9, 2e-9),
            Operations.triggerCountDistribution(PORT, CLOCK, 1e-6, "distribution", 1e-9, 2e-9),
            Operations.thresholdedTriggerCount(
                PORT, CLOCK, 1e-6, 2, TriggerCondition.LESS_THAN, "many", false, "m2"),
            Operations.timetag(
                1e-6, DIGITAL, "q0.digital", "tag", false, TimeSource.LAST, TimeRef.PORT, "q1:switch", 1e-9,
                2e-9),
            Operations.timetagTrace(1e-6, DIGITAL, "q0.digital", "tags", TimeRef.PORT, "q1:switch", 1e-9, 2e-9),
            Operations.markerPulse(1e-6, DIGITAL, "q0.digital", 1e-9, 2e-9),
            Operations.timestamp(DIGITAL, "q0.digital"),
            Operations.loopOperation(pulse, 3, LoopStrategy.UNROLLED),
            Operations.loopOperation(Operations.steppedOperation(real, 0.05), 2),
            Operations.conditionalOperation(pulse, "m0", List.of("m1"), TriggerOperator.AND)));
        Map<String, Double> clocks = new LinkedHashMap<>();
        clocks.put("q0.01", 5.1e9);
        clocks.put("q0.ro", 7e9);
        ScheduleBuilder builder = new ScheduleBuilder("every operation", 2, clocks, 1e-3);
        Function<String, Placement> after = label -> new Placement().withLabel(label);
        builder.add(pulse, after.apply("first"));
        builder.add(pulse, after.apply("second").withRelTime(1e-7).withRefOp("first")
            .withRefPt(ReferencePoint.START).withRefPtNew(ReferencePoint.CENTER));
        builder.add(pulse, new Placement().withTimingConstraints(List.of(new TimingConstraint()
            .withRelTime(2e-7).withRefSchedulable("first")
            .withRefPt(ReferencePoint.CENTER).withRefPtNew(ReferencePoint.END))));
        all.forEach(builder::add);
        try (Schedule inner = new ScheduleBuilder("inner", 2).add(pulse).build()) {
            return builder.add(inner).build();
        }
    }
}
