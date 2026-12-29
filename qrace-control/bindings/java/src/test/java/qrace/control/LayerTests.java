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

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.lang.ref.WeakReference;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicLong;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.junit.jupiter.api.Test;
import qrace.control.QraceControlLayer.QraceControlAcquisitionProtocol;
import qrace.control.QraceControlLayer.QraceControlAcquisitionResult;
import qrace.control.QraceControlLayer.QraceControlApi;
import qrace.control.QraceControlLayer.QraceControlBinMode;
import qrace.control.QraceControlLayer.QraceControlComplex;
import qrace.control.QraceControlLayer.QraceControlConversionOptions;
import qrace.control.QraceControlLayer.QraceControlDeviceConfig;
import qrace.control.QraceControlLayer.QraceControlHardwareConfig;
import qrace.control.QraceControlLayer.QraceControlNumbers;
import qrace.control.QraceControlLayer.QraceControlOperation;
import qrace.control.QraceControlLayer.QraceControlOutput;
import qrace.control.QraceControlLayer.QraceControlOutputType;
import qrace.control.QraceControlLayer.QraceControlOutputs;
import qrace.control.QraceControlLayer.QraceControlSchedule;
import qrace.control.QraceControlLayer.QraceControlScheduleBuilder;
import qrace.control.QraceControlLayer.QraceControlSpiModule;
import qrace.control.QraceControlLayer.QraceControlSpiModuleType;
import qrace.control.QraceControlLayer.QraceControlSpiRack;
import qrace.control.QraceControlLayer.QraceControlTimingConstraint;
import qrace.control.QraceControlLayer.QraceControlValuesKind;
import qrace.control.QraceTwinLayer.QraceControlFormat;
import qrace.control.QraceTwinLayer.QraceControlTwin;
import qrace.control.QraceTwinLayer.QraceTwinAddresses;
import qrace.control.QraceTwinLayer.QraceTwinApi;
import qrace.control.QraceTwinLayer.QraceTwinChip;
import qrace.control.QraceTwinLayer.QraceTwinChipValues;
import qrace.control.QraceTwinLayer.QraceTwinCoupler;
import qrace.control.QraceTwinLayer.QraceTwinPhaseDirection;
import qrace.control.QraceTwinLayer.QraceTwinResonator;
import qrace.control.QraceTwinLayer.QraceTwinTransmon;
import qrace.control.QraceTwinLayer.QraceTwinWiring;
import qrace.control.tests.utils.Repository;

/** The generated layers, called as the package calls them. */
class LayerTests {
    private static final Path ABI_PATH = Repository.getPath("crates/interface/c/abi.json");
    private static final Path PROGRAM_PATH = Repository.getPath("crates/interface/rust/examples/data/program.qasm");
    private static final Path DEVICE_PATH = Repository.getPath("tests/reference/devices/one_qubit.json");
    private static final Path CHIP_PATH = Repository.getPath("crates/twin/twin/tests/data/pair_chip.toml");
    private static final Path WIRING_PATH = Repository.getPath("crates/twin/twin/tests/data/pair_wiring.toml");

    private static final QraceControlLayer.QraceControlFormat JSON = QraceControlLayer.QraceControlFormat.JSON;

    /** How long, in ms, threads that should end are waited for, before the test says they never will. */
    private static final long PATIENCE = 60_000;

    /** A program whose third line has a character no program has, at column 3. */
    private static final String BROKEN_PROGRAM = "qubit q;\n\n  ¤";

    /** The package opens the libraries: the layers alone look for them where the system does. */
    LayerTests() throws IOException {
        DeviceConfig.fromFile(DEVICE_PATH).close();
        Chip.fromFile(CHIP_PATH).close();
    }

    @Test
    void only_the_package_sees_the_layers() {
        assertFalse(Modifier.isPublic(QraceControlLayer.class.getModifiers()));
        assertFalse(Modifier.isPublic(QraceTwinLayer.class.getModifiers()));
    }

    @Test
    void the_version_is_that_of_the_librarys_source() throws Exception {
        Matcher version = Pattern.compile("\"version\": \"([^\"]+)\"").matcher(Files.readString(ABI_PATH));
        assertTrue(version.find(), "abi.json has no version");
        assertEquals(version.group(1), QraceControlApi.VERSION);
    }

    @Test
    void the_library_that_is_loaded_says_the_version_of_its_source() {
        assertEquals(QraceControlApi.VERSION, QraceControlApi.getVersion());
        assertEquals(QraceTwinApi.VERSION, QraceTwinApi.getVersion());
    }

    @Test
    void a_syntax_error_is_an_exception_with_its_line_and_column() {
        ControlException error = parseBroken(BROKEN_PROGRAM);

        assertEquals(ErrorKind.INVALID_INPUT, error.getKind());
        assertEquals(3, error.getLine());
        assertEquals(3, error.getColumn());
        assertTrue(error.getMessage().contains("line 3, column 3"), error.getMessage());
    }

    @Test
    void an_error_is_read_on_the_thread_that_failed() throws Exception {
        String[] programs = {"¤", BROKEN_PROGRAM};
        int[] lines = {1, 3};
        AtomicInteger misplaced = new AtomicInteger(0);
        Thread[] threads = new Thread[2];
        for (int index = 0; index < 2; index++) {
            int which = index;
            threads[index] = new Thread(() -> {
                for (int round = 0; round < 200; round++) {
                    if (parseBroken(programs[which]).getLine() != lines[which]) {
                        misplaced.incrementAndGet();
                    }
                }
            });
            threads[index].start();
        }
        for (Thread thread : threads) {
            thread.join();
        }

        assertEquals(0, misplaced.get());
    }

    @Test
    void a_handle_is_used_closed_early_and_refused_after() throws Exception {
        QraceControlSchedule schedule = QraceControlApi.convertToSchedule(Files.readString(PROGRAM_PATH), null);
        assertTrue(QraceControlApi.scheduleToJson(schedule).startsWith("{"), "the schedule is no JSON object");

        schedule.close();
        schedule.close();

        assertTrue(schedule.isClosed(), "the schedule is still open");
        try {
            QraceControlApi.scheduleToJson(schedule);
        } catch (IllegalStateException error) {
            return;
        }
        throw new AssertionError("a closed schedule was used");
    }

    @Test
    void a_handle_nobody_holds_is_let_go_of_for_the_cleaner_to_free() throws Exception {
        List<WeakReference<QraceControlConversionOptions>> handles = new ArrayList<>();
        for (int round = 0; round < 1000; round++) {
            handles.add(new WeakReference<>(QraceControlApi.conversionOptionsNew()));
        }

        long held = handles.size();
        for (int attempt = 0; attempt < 50 && held > 0; attempt++) {
            System.gc();
            Thread.sleep(20);
            held = handles.stream().filter(handle -> handle.get() != null).count();
        }

        assertEquals(0L, held);
    }

    @Test
    void a_call_waits_for_a_handle_another_thread_is_using() throws Exception {
        String program = "qubit q;\n" + "x q;\n".repeat(1_000_000);
        AtomicLong start = new AtomicLong();
        AtomicLong inspected = new AtomicLong();
        CountDownLatch isInspecting = new CountDownLatch(1);
        try (QraceControlConversionOptions options = QraceControlApi.conversionOptionsNew()) {
            Thread inspecting = new Thread(() -> {
                start.set(System.nanoTime());
                isInspecting.countDown();
                QraceControlApi.qasmInspect(program, options);
                inspected.set(System.nanoTime());
            });

            inspecting.start();
            isInspecting.await();
            Thread.sleep(50);
            QraceControlApi.conversionOptionsAddInclude(options, "gates.inc", "gate h q { }");
            long changed = System.nanoTime();
            inspecting.join();

            // A busy computer may run either thread late: a change that did not wait is still made long before the end.
            boolean hasWaited = changed - start.get() > (inspected.get() - start.get()) / 2;
            assertTrue(hasWaited, "the options were changed while a call was reading them");
        }
    }

    @Test
    void a_call_does_not_wait_for_a_handle_that_several_may_read() throws Exception {
        String program = readExample("two_qubits.qasm") + "// a comment\n".repeat(4_000_000);
        AtomicBoolean isCompiled = new AtomicBoolean(false);
        try (QraceControlDeviceConfig device = QraceControlApi.deviceConfigRead(readExample("two_qubits_device_config.json"), JSON);
            QraceControlHardwareConfig hardware = QraceControlApi.hardwareConfigRead(readExample("two_qubits_hardware_config.json"), JSON)) {
            Thread compiling = new Thread(() -> {
                QraceControlApi.compile(program, device, hardware, 1, null).close();
                isCompiled.set(true);
            });

            compiling.start();
            Thread.sleep(50);
            QraceControlApi.deviceConfigToJson(device);
            boolean wasCompiled = isCompiled.get();
            compiling.join();

            assertFalse(wasCompiled, "the call waited for the device");
            assertTrue(isCompiled.get(), "the program was not compiled");
        }
    }

    private static String readExample(String name) throws IOException {
        return Files.readString(PROGRAM_PATH.resolveSibling(name));
    }

    @Test
    void calls_that_take_two_handles_in_opposite_orders_do_not_wait_for_each_other() throws Exception {
        int rounds = 100_000;
        AtomicInteger settings = new AtomicInteger();
        AtomicInteger refusals = new AtomicInteger();
        try (QraceControlDeviceConfig device = readDevice(); QraceControlConversionOptions options = QraceControlApi.conversionOptionsNew()) {
            boolean haveEnded = runTogether(
                () -> {
                    for (int round = 0; round < rounds; round++) {
                        QraceControlApi.conversionOptionsSetDevice(options, device);
                        settings.incrementAndGet();
                    }
                },
                () -> {
                    for (int round = 0; round < rounds; round++) {
                        try {
                            QraceControlApi.compile("", device, null, 1, options);
                        } catch (ControlException error) {
                            // For want of a hardware configuration, once it holds the device and the options.
                            refusals.incrementAndGet();
                        }
                    }
                });

            assertTrue(haveEnded, "the two threads wait for each other");
            assertEquals(rounds, settings.get());
            assertEquals(rounds, refusals.get());
        }
    }

    @Test
    void a_refused_call_lets_go_of_the_handles_it_took() throws Exception {
        AtomicBoolean isSet = new AtomicBoolean(false);
        try (QraceControlDeviceConfig device = readDevice(); QraceControlConversionOptions options = QraceControlApi.conversionOptionsNew()) {
            // Made after the device, so that the call holds the device when it is refused.
            QraceControlConversionOptions closed = QraceControlApi.conversionOptionsNew();
            closed.close();
            boolean isRefused = false;
            try {
                QraceControlApi.compile("", device, null, 1, closed);
            } catch (IllegalStateException error) {
                isRefused = true;
            }
            boolean haveEnded = runTogether(() -> {
                QraceControlApi.conversionOptionsSetDevice(options, device);
                isSet.set(true);
            });

            assertTrue(isRefused, "closed options were used");
            assertTrue(haveEnded && isSet.get(), "the device is still held");
        }
    }

    private static QraceControlDeviceConfig readDevice() throws Exception {
        return QraceControlApi.deviceConfigRead(Files.readString(DEVICE_PATH), JSON);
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

    @Test
    void structs_cross_both_ways_with_their_arrays() {
        String program = "qubit q; bit c; c = measure q; output int[8] sign; sign = 1 - 2 * int(c); "
            + "output array[bool, 2] flags; flags[0] = bool(c); flags[1] = true;";
        QraceControlAcquisitionResult result = new QraceControlAcquisitionResult(
            "c", QraceControlAcquisitionProtocol.THRESHOLDED_IQ_INTEGRATION, QraceControlBinMode.APPEND, 2,
            QraceControlValuesKind.THRESHOLDED, new double[] {1.0, 0.0}, new double[0], new long[0], new long[0],
            new long[0]);
        QraceControlAcquisitionResult[] results = {result};

        try (QraceControlOutputs outputs = QraceControlApi.computeOutputs(program, null, results, 2)) {
            assertEquals(2L, QraceControlApi.outputsGetCount(outputs));
            QraceControlOutput flags = QraceControlApi.outputsGet(outputs, 0);
            QraceControlOutput sign = QraceControlApi.outputsGet(outputs, 1);

            assertEquals("flags", flags.name());
            assertEquals(QraceControlOutputType.BOOL, flags.outputType());
            assertTrue(Arrays.equals(new long[] {2}, flags.shape()), Arrays.toString(flags.shape()));
            assertTrue(
                Arrays.equals(new boolean[] {true, true, false, true}, flags.bools()),
                Arrays.toString(flags.bools()));
            assertEquals("sign", sign.name());
            assertEquals(QraceControlOutputType.INT, sign.outputType());
            assertEquals(8L, sign.width());
            assertTrue(Arrays.equals(new long[] {-1, 1}, sign.integers()), Arrays.toString(sign.integers()));
            assertEquals(0, sign.bools().length);
        }
        try (QraceControlNumbers numbers = QraceControlApi.qbloxJoinBits(results, "c")) {
            long[] bits = QraceControlApi.numbersGet(numbers);
            assertTrue(Arrays.equals(new long[] {1, 0}, bits), Arrays.toString(bits));
        }
    }

    @Test
    void a_struct_is_passed_by_value() {
        QraceControlComplex amplitude = new QraceControlComplex(0.4375, -0.15625);
        try (QraceControlScheduleBuilder builder = QraceControlApi.scheduleBuilderNew("pulse", 1);
                QraceControlOperation pulse = QraceControlApi.operationSquarePulse(amplitude, 2e-8, "q0:mw", null, 0.0)) {
            QraceControlApi.scheduleBuilderAdd(builder, pulse, null, new QraceControlTimingConstraint[0]);
            try (QraceControlSchedule schedule = QraceControlApi.scheduleBuilderBuild(builder)) {
                String json = QraceControlApi.scheduleToJson(schedule);
                assertTrue(json.contains("0.4375") && json.contains("-0.15625"), json);
            }
        }
    }

    @Test
    void the_twins_chip_is_made_of_values_and_read_back() {
        QraceTwinTransmon transmon = new QraceTwinTransmon(
            "q0", 4.8e9, -230e6, 25e6, 60e-6, 50e-6, QraceTwinPhaseDirection.AHEAD, 0.02, 1e3);
        QraceTwinResonator resonator = new QraceTwinResonator("q0", 6.5e9, -1e6, 6.502e9, 0.5, 1e6, 2e4);
        QraceTwinChipValues values = new QraceTwinChipValues(
            new QraceTwinTransmon[] {transmon}, new QraceTwinResonator[] {resonator}, new QraceTwinCoupler[0],
            null, null, null);

        try (QraceTwinChip chip = QraceTwinApi.chipNew(values)) {
            QraceTwinChipValues read = QraceTwinApi.chipGetValues(chip);

            assertEquals(transmon, read.transmons()[0]);
            assertEquals(resonator, read.resonators()[0]);
            assertEquals(0, read.couplers().length);
            assertEquals(Boolean.TRUE, read.staticZz());
            assertEquals(null, read.noiseSeed());
        }

        QraceTwinTransmon slow = new QraceTwinTransmon(
            "q0", 4.8e9, -230e6, 25e6, 60e-6, 1.0, QraceTwinPhaseDirection.AHEAD, 0.02, 1e3);
        QraceTwinChipValues slowValues = new QraceTwinChipValues(
            new QraceTwinTransmon[] {slow}, values.resonators(), values.couplers(), null, null, null);
        try {
            QraceTwinApi.chipNew(slowValues).close();
        } catch (ControlException error) {
            assertEquals(ErrorKind.INVALID_INPUT, error.getKind());
            assertTrue(error.getMessage().contains("longer than twice its t1"), error.getMessage());
            return;
        }
        throw new AssertionError("a transmon whose t2 is too long was taken");
    }

    @Test
    void arrays_that_share_a_length_must_be_as_long_as_each_other() {
        QraceControlApi.operationStretchDelay(1e-7, new String[] {"a", "b"}, new double[] {0.5, 2.0}).close();

        try {
            QraceControlApi.operationStretchDelay(1e-7, new String[] {"a", "b"}, new double[] {0.5}).close();
        } catch (IllegalArgumentException error) {
            return;
        }
        throw new AssertionError("two names were taken with one factor");
    }

    @Test
    void arrays_in_place_cross_both_ways_and_take_as_many_values_as_they_have_room_for() throws Exception {
        QraceTwinChipValues values;
        try (QraceTwinChip chip = QraceTwinApi.chipRead(Files.readString(CHIP_PATH), QraceControlFormat.TOML)) {
            values = QraceTwinApi.chipGetValues(chip);
        }
        QraceTwinCoupler coupler = values.couplers()[0];
        assertTrue(Arrays.equals(new String[] {"q0", "q1"}, coupler.transmons()), Arrays.toString(coupler.transmons()));
        assertTrue(Arrays.equals(new double[] {80e6, 80e6}, coupler.couplings()), Arrays.toString(coupler.couplings()));

        try (QraceTwinChip copy = QraceTwinApi.chipNew(values)) {
            QraceTwinCoupler copied = QraceTwinApi.chipGetValues(copy).couplers()[0];
            assertTrue(Arrays.equals(coupler.transmons(), copied.transmons()), Arrays.toString(copied.transmons()));
            assertTrue(Arrays.equals(coupler.couplings(), copied.couplings()), Arrays.toString(copied.couplings()));
        }

        QraceTwinCoupler withOneCoupling = new QraceTwinCoupler(
            coupler.name(), coupler.transmons(), coupler.maxFrequency(), coupler.asymmetry(),
            coupler.anharmonicity(), new double[] {80e6}, coupler.directCoupling(), coupler.t1(), coupler.t2(),
            coupler.fluxOffset(), coupler.fluxPerCurrent(), coupler.fluxPerAmplitude());
        QraceTwinChipValues refused = new QraceTwinChipValues(
            values.transmons(), values.resonators(), new QraceTwinCoupler[] {withOneCoupling},
            values.staticZz(), values.noiseSeed(), values.fluxPhaseBins());
        try {
            QraceTwinApi.chipNew(refused).close();
        } catch (IllegalArgumentException error) {
            return;
        }
        throw new AssertionError("a coupler with one coupling was taken");
    }

    @Test
    void a_twin_is_started_and_its_rack_answers_with_several_results() throws Exception {
        try (QraceTwinChip chip = QraceTwinApi.chipRead(Files.readString(CHIP_PATH), QraceControlFormat.TOML);
                QraceTwinWiring wiring = QraceTwinApi.wiringRead(Files.readString(WIRING_PATH), QraceControlFormat.TOML);
                QraceControlTwin running = QraceTwinApi.start(chip, wiring, null)) {
            QraceTwinAddresses addresses = QraceTwinApi.getAddresses(running);
            assertTrue(addresses.cluster() != null, "the twin's cluster has no address");
            assertEquals(1, addresses.racks().length);
            assertEquals("spi", addresses.racks()[0].name());

            try (QraceControlSpiRack rack = QraceControlApi.spiRackConnect(addresses.racks()[0].address(), 5000)) {
                QraceControlApi.SpiRackGetBatteryVoltagesResult voltages = QraceControlApi.spiRackGetBatteryVoltages(rack);
                QraceControlApi.spiRackAddSpiModule(rack, 1, QraceControlSpiModuleType.S4G);
                QraceControlSpiModule[] modules = QraceControlApi.spiRackGetModules(rack).modules();

                assertTrue(voltages.positive() > 0 && voltages.negative() < 0, voltages.toString());
                assertEquals(1, modules.length);
                assertEquals(new QraceControlSpiModule(1, QraceControlSpiModuleType.S4G), modules[0]);
            }
        }
    }

    private static ControlException parseBroken(String program) {
        try {
            QraceControlApi.qasmParse(program);
        } catch (ControlException error) {
            return error;
        }
        throw new AssertionError("a broken program was parsed");
    }
}
