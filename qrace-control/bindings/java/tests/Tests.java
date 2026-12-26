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

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

import rfqontrol.generated.RfqAcquisitionProtocol;
import rfqontrol.generated.RfqAcquisitionResult;
import rfqontrol.generated.RfqApi;
import rfqontrol.generated.RfqBinMode;
import rfqontrol.generated.RfqException;
import rfqontrol.generated.RfqComplex;
import rfqontrol.generated.RfqConversionOptions;
import rfqontrol.generated.RfqNumbers;
import rfqontrol.generated.RfqOperation;
import rfqontrol.generated.RfqOutput;
import rfqontrol.generated.RfqOutputType;
import rfqontrol.generated.RfqOutputs;
import rfqontrol.generated.RfqSchedule;
import rfqontrol.generated.RfqScheduleBuilder;
import rfqontrol.generated.RfqStatus;
import rfqontrol.generated.RfqTimingConstraint;
import rfqontrol.generated.RfqValuesKind;
import rfqontrol.twin.generated.RfqTwinApi;
import rfqontrol.twin.generated.RfqTwinChip;
import rfqontrol.twin.generated.RfqTwinChipValues;
import rfqontrol.twin.generated.RfqTwinCoupler;
import rfqontrol.twin.generated.RfqTwinException;
import rfqontrol.twin.generated.RfqTwinPhaseDirection;
import rfqontrol.twin.generated.RfqTwinResonator;
import rfqontrol.twin.generated.RfqTwinStatus;
import rfqontrol.twin.generated.RfqTwinTransmon;

/**
 * Checks the generated layer against the built libraries. Run it from the root of the
 * repository, with the libraries where the system looks for one: see run.sh.
 */
public final class Tests {
    private static final Path ABI_PATH = Path.of("crates/interface/c/abi.json");
    private static final Path PROGRAM_PATH = Path.of("crates/interface/rust/examples/data/program.qasm");

    /** A program whose third line has a character no program has, at column 3. */
    private static final String BROKEN_PROGRAM = "qubit q;\n\n  ¤";

    private Tests() {
    }

    /** A test, which fails by throwing. */
    private interface Test {
        void run() throws Exception;
    }

    public static void main(String[] arguments) {
        int failures = 0;
        failures += run("the version is that of the library's source", Tests::theVersionIsThatOfTheSource);
        failures += run("a syntax error is an exception with its line and column", Tests::aSyntaxErrorHasItsPlace);
        failures += run("an error is read on the thread that failed", Tests::anErrorIsReadOnItsThread);
        failures += run("a handle is used, closed early, and refused after", Tests::aHandleIsClosedEarly);
        failures += run("a handle nobody closes is freed by the cleaner", Tests::aHandleIsFreedByTheCleaner);
        failures += run("a call waits for a handle another thread is using", Tests::aCallWaitsForAHandleInUse);
        failures += run("structs cross both ways with their arrays", Tests::structsCrossBothWays);
        failures += run("a struct is passed by value", Tests::aStructIsPassedByValue);
        failures += run("the twin's chip is made of values and read back", Tests::theTwinsChipIsReadBack);
        System.out.println(failures == 0 ? "all passed" : failures + " failed");
        System.exit(failures == 0 ? 0 : 1);
    }

    private static int run(String name, Test test) {
        try {
            test.run();
            System.out.println("ok   " + name);
            return 0;
        } catch (Exception | AssertionError error) {
            System.out.println("FAIL " + name + ": " + error);
            return 1;
        }
    }

    private static void theVersionIsThatOfTheSource() throws Exception {
        Matcher version = Pattern.compile("\"version\": \"([^\"]+)\"").matcher(Files.readString(ABI_PATH));
        check(version.find(), "abi.json has no version");
        checkEqual(version.group(1), RfqApi.VERSION);
    }

    private static void aSyntaxErrorHasItsPlace() {
        RfqException error = parseBroken(BROKEN_PROGRAM);

        checkEqual(RfqStatus.INVALID_INPUT, error.kind());
        checkEqual(3L, error.line());
        checkEqual(3L, error.column());
        check(error.getMessage().contains("line 3, column 3"), error.getMessage());
    }

    private static void anErrorIsReadOnItsThread() throws Exception {
        String[] programs = {"¤", BROKEN_PROGRAM};
        long[] lines = new long[2];
        Thread[] threads = new Thread[2];
        for (int index = 0; index < 2; index++) {
            int which = index;
            threads[index] = new Thread(() -> {
                for (int round = 0; round < 200; round++) {
                    lines[which] = parseBroken(programs[which]).line();
                }
            });
            threads[index].start();
        }
        for (Thread thread : threads) {
            thread.join();
        }

        checkEqual(1L, lines[0]);
        checkEqual(3L, lines[1]);
    }

    private static void aHandleIsClosedEarly() throws Exception {
        RfqSchedule schedule = RfqApi.convertToSchedule(Files.readString(PROGRAM_PATH), null);
        check(RfqApi.scheduleToJson(schedule).startsWith("{"), "the schedule is no JSON object");

        schedule.close();
        schedule.close();

        check(schedule.isClosed(), "the schedule is still open");
        try {
            RfqApi.scheduleToJson(schedule);
        } catch (IllegalStateException error) {
            return;
        }
        throw new AssertionError("a closed schedule was used");
    }

    private static void aHandleIsFreedByTheCleaner() throws Exception {
        for (int round = 0; round < 1000; round++) {
            RfqApi.conversionOptionsNew();
        }
        System.gc();
        Thread.sleep(100);
    }

    private static void aCallWaitsForAHandleInUse() throws Exception {
        String program = "qubit q;\n" + "x q;\n".repeat(1_000_000);
        AtomicBoolean isInspected = new AtomicBoolean(false);
        try (RfqConversionOptions options = RfqApi.conversionOptionsNew()) {
            Thread inspecting = new Thread(() -> {
                RfqApi.qasmInspect(program, options);
                isInspected.set(true);
            });

            inspecting.start();
            Thread.sleep(50);
            RfqApi.conversionOptionsAddInclude(options, "gates.inc", "gate h q { }");
            // The other thread says that it is done a moment after it lets go of the options.
            inspecting.join(50);
            boolean wasInspected = isInspected.get();
            inspecting.join();

            check(wasInspected, "the options were changed while a call was reading them");
        }
    }

    private static void structsCrossBothWays() {
        String program = "qubit q; bit c; c = measure q; output int[8] sign; sign = 1 - 2 * int(c); "
            + "output array[bool, 2] flags; flags[0] = bool(c); flags[1] = true;";
        RfqAcquisitionResult result = new RfqAcquisitionResult(
            "c", RfqAcquisitionProtocol.THRESHOLDED_IQ_INTEGRATION, RfqBinMode.APPEND, 2,
            RfqValuesKind.THRESHOLDED, new double[] {1.0, 0.0}, new double[0], new long[0], new long[0],
            new long[0]);
        RfqAcquisitionResult[] results = {result};

        try (RfqOutputs outputs = RfqApi.computeOutputs(program, null, results, 2)) {
            checkEqual(2L, RfqApi.outputsGetCount(outputs));
            RfqOutput flags = RfqApi.outputsGet(outputs, 0);
            RfqOutput sign = RfqApi.outputsGet(outputs, 1);

            checkEqual("flags", flags.name());
            checkEqual(RfqOutputType.BOOL, flags.outputType());
            check(Arrays.equals(new long[] {2}, flags.shape()), Arrays.toString(flags.shape()));
            check(Arrays.equals(new boolean[] {true, true, false, true}, flags.bools()), Arrays.toString(flags.bools()));
            checkEqual("sign", sign.name());
            checkEqual(RfqOutputType.INT, sign.outputType());
            checkEqual(8L, sign.width());
            check(Arrays.equals(new long[] {-1, 1}, sign.integers()), Arrays.toString(sign.integers()));
            checkEqual(0, sign.bools().length);
        }
        try (RfqNumbers numbers = RfqApi.qbloxJoinBits(results, "c")) {
            long[] bits = RfqApi.numbersGet(numbers);
            check(Arrays.equals(new long[] {1, 0}, bits), Arrays.toString(bits));
        }
    }

    private static void aStructIsPassedByValue() {
        RfqComplex amplitude = new RfqComplex(0.4375, -0.15625);
        try (RfqScheduleBuilder builder = RfqApi.scheduleBuilderNew("pulse", 1);
                RfqOperation pulse = RfqApi.operationSquarePulse(amplitude, 2e-8, "q0:mw", null, 0.0)) {
            RfqApi.scheduleBuilderAdd(builder, pulse, null, new RfqTimingConstraint[0]);
            try (RfqSchedule schedule = RfqApi.scheduleBuilderBuild(builder)) {
                String json = RfqApi.scheduleToJson(schedule);
                check(json.contains("0.4375") && json.contains("-0.15625"), json);
            }
        }
    }

    private static void theTwinsChipIsReadBack() {
        RfqTwinTransmon transmon = new RfqTwinTransmon(
            "q0", 4.8e9, -230e6, 25e6, 60e-6, 50e-6, RfqTwinPhaseDirection.AHEAD, 0.02, 1e3);
        RfqTwinResonator resonator = new RfqTwinResonator("q0", 6.5e9, -1e6, 6.502e9, 0.5, 1e6, 2e4);
        RfqTwinChipValues values = new RfqTwinChipValues(
            new RfqTwinTransmon[] {transmon}, new RfqTwinResonator[] {resonator}, new RfqTwinCoupler[0],
            null, null, null);

        try (RfqTwinChip chip = RfqTwinApi.chipNew(values)) {
            RfqTwinChipValues read = RfqTwinApi.chipGetValues(chip);

            checkEqual(transmon, read.transmons()[0]);
            checkEqual(resonator, read.resonators()[0]);
            checkEqual(0, read.couplers().length);
            checkEqual(Boolean.TRUE, read.staticZz());
            checkEqual(null, read.noiseSeed());
        }

        RfqTwinTransmon slow = new RfqTwinTransmon(
            "q0", 4.8e9, -230e6, 25e6, 60e-6, 1.0, RfqTwinPhaseDirection.AHEAD, 0.02, 1e3);
        RfqTwinChipValues slowValues = new RfqTwinChipValues(
            new RfqTwinTransmon[] {slow}, values.resonators(), values.couplers(), null, null, null);
        try {
            RfqTwinApi.chipNew(slowValues).close();
        } catch (RfqTwinException error) {
            checkEqual(RfqTwinStatus.INVALID_INPUT, error.kind());
            check(error.getMessage().contains("longer than twice its t1"), error.getMessage());
            return;
        }
        throw new AssertionError("a transmon whose t2 is too long was taken");
    }

    private static RfqException parseBroken(String program) {
        try {
            RfqApi.qasmParse(program);
        } catch (RfqException error) {
            return error;
        }
        throw new AssertionError("a broken program was parsed");
    }

    private static void check(boolean isTrue, String message) {
        if (!isTrue) {
            throw new AssertionError(message);
        }
    }

    private static void checkEqual(Object expected, Object actual) {
        check(java.util.Objects.equals(expected, actual), "expected " + expected + ", got " + actual);
    }
}
