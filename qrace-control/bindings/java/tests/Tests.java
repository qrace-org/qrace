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

import java.lang.ref.WeakReference;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

import rfqontrol.generated.RfqAcquisitionProtocol;
import rfqontrol.generated.RfqAcquisitionResult;
import rfqontrol.generated.RfqApi;
import rfqontrol.generated.RfqBinMode;
import rfqontrol.generated.RfqException;
import rfqontrol.generated.RfqComplex;
import rfqontrol.generated.RfqConversionOptions;
import rfqontrol.generated.RfqDeviceConfig;
import rfqontrol.generated.RfqNumbers;
import rfqontrol.generated.RfqOperation;
import rfqontrol.generated.RfqOutput;
import rfqontrol.generated.RfqOutputType;
import rfqontrol.generated.RfqOutputs;
import rfqontrol.generated.RfqSchedule;
import rfqontrol.generated.RfqScheduleBuilder;
import rfqontrol.generated.RfqSpiModule;
import rfqontrol.generated.RfqSpiModuleType;
import rfqontrol.generated.RfqSpiRack;
import rfqontrol.generated.RfqStatus;
import rfqontrol.generated.RfqTimingConstraint;
import rfqontrol.generated.RfqValuesKind;
import rfqontrol.twin.generated.RfqFormat;
import rfqontrol.twin.generated.RfqTwin;
import rfqontrol.twin.generated.RfqTwinAddresses;
import rfqontrol.twin.generated.RfqTwinApi;
import rfqontrol.twin.generated.RfqTwinChip;
import rfqontrol.twin.generated.RfqTwinChipValues;
import rfqontrol.twin.generated.RfqTwinCoupler;
import rfqontrol.twin.generated.RfqTwinException;
import rfqontrol.twin.generated.RfqTwinPhaseDirection;
import rfqontrol.twin.generated.RfqTwinResonator;
import rfqontrol.twin.generated.RfqTwinStatus;
import rfqontrol.twin.generated.RfqTwinTransmon;
import rfqontrol.twin.generated.RfqTwinWiring;

/**
 * Checks the generated layer against the built libraries. Run it from the root of the
 * repository, with the libraries where the system looks for one: see run.sh.
 */
public final class Tests {
    private static final Path ABI_PATH = Path.of("crates/interface/c/abi.json");
    private static final Path PROGRAM_PATH = Path.of("crates/interface/rust/examples/data/program.qasm");
    private static final Path DEVICE_PATH = Path.of("tests/reference/devices/one_qubit.json");
    private static final Path CHIP_PATH = Path.of("crates/twin/twin/tests/data/pair_chip.toml");
    private static final Path WIRING_PATH = Path.of("crates/twin/twin/tests/data/pair_wiring.toml");

    /** How long, in ms, threads that should end are waited for, before the test says they never will. */
    private static final long PATIENCE = 60_000;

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
        failures += run("a handle nobody holds is let go of, for the cleaner to free", Tests::aHandleNobodyHoldsIsLetGoOf);
        failures += run("a call waits for a handle another thread is using", Tests::aCallWaitsForAHandleInUse);
        failures += run(
            "calls that take two handles in opposite orders do not wait for each other",
            Tests::oppositeOrdersDoNotDeadlock);
        failures += run("a refused call lets go of the handles it took", Tests::aRefusedCallLetsGoOfItsHandles);
        failures += run("structs cross both ways with their arrays", Tests::structsCrossBothWays);
        failures += run("arrays that share a length must be as long as each other", Tests::arraysShareALength);
        failures += run("a struct is passed by value", Tests::aStructIsPassedByValue);
        failures += run("the twin's chip is made of values and read back", Tests::theTwinsChipIsReadBack);
        failures += run(
            "arrays in place cross both ways, and take as many values as they have room for",
            Tests::arraysInPlaceCross);
        failures += run("a twin is started, and its rack answers with several results", Tests::aTwinIsStarted);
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
        long[] lines = {1, 3};
        AtomicInteger misplaced = new AtomicInteger(0);
        Thread[] threads = new Thread[2];
        for (int index = 0; index < 2; index++) {
            int which = index;
            threads[index] = new Thread(() -> {
                for (int round = 0; round < 200; round++) {
                    if (parseBroken(programs[which]).line() != lines[which]) {
                        misplaced.incrementAndGet();
                    }
                }
            });
            threads[index].start();
        }
        for (Thread thread : threads) {
            thread.join();
        }

        checkEqual(0, misplaced.get());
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

    private static void aHandleNobodyHoldsIsLetGoOf() throws Exception {
        List<WeakReference<RfqConversionOptions>> handles = new ArrayList<>();
        for (int round = 0; round < 1000; round++) {
            handles.add(new WeakReference<>(RfqApi.conversionOptionsNew()));
        }

        long held = handles.size();
        for (int attempt = 0; attempt < 50 && held > 0; attempt++) {
            System.gc();
            Thread.sleep(20);
            held = handles.stream().filter(handle -> handle.get() != null).count();
        }

        checkEqual(0L, held);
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

    private static void oppositeOrdersDoNotDeadlock() throws Exception {
        int rounds = 100_000;
        AtomicInteger settings = new AtomicInteger();
        AtomicInteger refusals = new AtomicInteger();
        try (RfqDeviceConfig device = readDevice(); RfqConversionOptions options = RfqApi.conversionOptionsNew()) {
            boolean haveEnded = runTogether(
                () -> {
                    for (int round = 0; round < rounds; round++) {
                        RfqApi.conversionOptionsSetDevice(options, device);
                        settings.incrementAndGet();
                    }
                },
                () -> {
                    for (int round = 0; round < rounds; round++) {
                        try {
                            RfqApi.compile("", device, null, 1, options);
                        } catch (RfqException error) {
                            // For want of a hardware configuration, once it holds the device and the options.
                            refusals.incrementAndGet();
                        }
                    }
                });

            check(haveEnded, "the two threads wait for each other");
            checkEqual(rounds, settings.get());
            checkEqual(rounds, refusals.get());
        }
    }

    private static void aRefusedCallLetsGoOfItsHandles() throws Exception {
        AtomicBoolean isSet = new AtomicBoolean(false);
        try (RfqDeviceConfig device = readDevice(); RfqConversionOptions options = RfqApi.conversionOptionsNew()) {
            // Made after the device, so that the call holds the device when it is refused.
            RfqConversionOptions closed = RfqApi.conversionOptionsNew();
            closed.close();
            boolean isRefused = false;
            try {
                RfqApi.compile("", device, null, 1, closed);
            } catch (IllegalStateException error) {
                isRefused = true;
            }
            boolean haveEnded = runTogether(() -> {
                RfqApi.conversionOptionsSetDevice(options, device);
                isSet.set(true);
            });

            check(isRefused, "closed options were used");
            check(haveEnded && isSet.get(), "the device is still held");
        }
    }

    private static RfqDeviceConfig readDevice() throws Exception {
        return RfqApi.deviceConfigRead(Files.readString(DEVICE_PATH), rfqontrol.generated.RfqFormat.JSON);
    }

    /**
     * Runs each on a thread of its own, and says whether all have ended in time. One that has
     * not is left behind: a daemon thread does not keep the program from ending.
     */
    private static boolean runTogether(Runnable... runs) throws Exception {
        List<Thread> threads = new ArrayList<>();
        for (Runnable run : runs) {
            Thread thread = new Thread(run);
            thread.setDaemon(true);
            thread.start();
            threads.add(thread);
        }
        boolean haveEnded = true;
        for (Thread thread : threads) {
            thread.join(PATIENCE);
            haveEnded &= !thread.isAlive();
        }
        return haveEnded;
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

    private static void arraysShareALength() {
        RfqApi.operationStretchDelay(1e-7, new String[] {"a", "b"}, new double[] {0.5, 2.0}).close();

        try {
            RfqApi.operationStretchDelay(1e-7, new String[] {"a", "b"}, new double[] {0.5}).close();
        } catch (IllegalArgumentException error) {
            return;
        }
        throw new AssertionError("two names were taken with one factor");
    }

    private static void arraysInPlaceCross() throws Exception {
        RfqTwinChipValues values;
        try (RfqTwinChip chip = RfqTwinApi.chipRead(Files.readString(CHIP_PATH), RfqFormat.TOML)) {
            values = RfqTwinApi.chipGetValues(chip);
        }
        RfqTwinCoupler coupler = values.couplers()[0];
        check(Arrays.equals(new String[] {"q0", "q1"}, coupler.transmons()), Arrays.toString(coupler.transmons()));
        check(Arrays.equals(new double[] {80e6, 80e6}, coupler.couplings()), Arrays.toString(coupler.couplings()));

        try (RfqTwinChip copy = RfqTwinApi.chipNew(values)) {
            RfqTwinCoupler copied = RfqTwinApi.chipGetValues(copy).couplers()[0];
            check(Arrays.equals(coupler.transmons(), copied.transmons()), Arrays.toString(copied.transmons()));
            check(Arrays.equals(coupler.couplings(), copied.couplings()), Arrays.toString(copied.couplings()));
        }

        RfqTwinCoupler withOneCoupling = new RfqTwinCoupler(
            coupler.name(), coupler.transmons(), coupler.maxFrequency(), coupler.asymmetry(),
            coupler.anharmonicity(), new double[] {80e6}, coupler.directCoupling(), coupler.t1(), coupler.t2(),
            coupler.fluxOffset(), coupler.fluxPerCurrent(), coupler.fluxPerAmplitude());
        RfqTwinChipValues refused = new RfqTwinChipValues(
            values.transmons(), values.resonators(), new RfqTwinCoupler[] {withOneCoupling},
            values.staticZz(), values.noiseSeed(), values.fluxPhaseBins());
        try {
            RfqTwinApi.chipNew(refused).close();
        } catch (IllegalArgumentException error) {
            return;
        }
        throw new AssertionError("a coupler with one coupling was taken");
    }

    private static void aTwinIsStarted() throws Exception {
        try (RfqTwinChip chip = RfqTwinApi.chipRead(Files.readString(CHIP_PATH), RfqFormat.TOML);
                RfqTwinWiring wiring = RfqTwinApi.wiringRead(Files.readString(WIRING_PATH), RfqFormat.TOML);
                RfqTwin running = RfqTwinApi.start(chip, wiring, null)) {
            RfqTwinAddresses addresses = RfqTwinApi.getAddresses(running);
            check(addresses.cluster() != null, "the twin's cluster has no address");
            checkEqual(1, addresses.racks().length);
            checkEqual("spi", addresses.racks()[0].name());

            try (RfqSpiRack rack = RfqApi.spiRackConnect(addresses.racks()[0].address(), 5000)) {
                RfqApi.SpiRackGetBatteryVoltagesResult voltages = RfqApi.spiRackGetBatteryVoltages(rack);
                RfqApi.spiRackAddSpiModule(rack, 1, RfqSpiModuleType.S4G);
                RfqSpiModule[] modules = RfqApi.spiRackGetModules(rack).modules();

                check(voltages.positive() > 0 && voltages.negative() < 0, voltages.toString());
                checkEqual(1, modules.length);
                checkEqual(new RfqSpiModule(1, RfqSpiModuleType.S4G), modules[0]);
            }
        }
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
