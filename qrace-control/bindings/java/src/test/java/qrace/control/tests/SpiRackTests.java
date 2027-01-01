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
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.time.Duration;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Test;
import qrace.control.ErrorKind;
import qrace.control.ControlException;
import qrace.control.Span;
import qrace.control.SpiModuleType;
import qrace.control.SpiRack;
import qrace.control.SpiRack.Ramp;
import qrace.control.tests.utils.Emulator;

/** An SPI rack, mirroring the tests of the Python package, on an emulated rack. */
class SpiRackTests {
    /** The address of the S4g of the emulated rack, and of its D5a. */
    private static final int S4G = 2;
    private static final int D5A = 4;
    private static final Duration TIMEOUT = Duration.ofSeconds(5);
    /** 40 mA at 20 mA a second: two seconds. */
    private static final Ramp SLOW = new Ramp(20e-3, 1e-4);
    private static final int ROUNDS = 40;
    /** One coupler, on the S4g, with a quick ramp. */
    private static final String SPI_CONFIG = """
        [q0_q1]
        spi_module_number = 2
        dac_name = "dac1"
        ramp_rate = 1.0
        ramp_max_step = 1e-3
        """;

    @Test
    void a_current_and_a_voltage_are_set_and_read_back() throws IOException {
        try (Emulator emulator = Emulator.start("spirack"); SpiRack rack = connect(emulator.address())) {
            rack.setCurrent(S4G, 1, 12.5e-3);
            rack.setVoltage(D5A, 9, -1.0);

            assertEquals(12.5e-3, rack.getCurrent(S4G, 1), 1e-12);
            assertEquals(-1.0, rack.getVoltage(D5A, 9));
            assertEquals(0.0, rack.getCurrent(S4G, 0));
            assertEquals(Map.of(S4G, SpiModuleType.S4G, D5A, SpiModuleType.D5A), rack.getModules());
        }
    }

    @Test
    void a_couplers_current_is_set_by_its_name() throws IOException {
        try (Emulator emulator = Emulator.start("spirack"); SpiRack rack = connect(emulator.address())) {
            rack.addCouplers(SPI_CONFIG);

            rack.setCouplerCurrent("q0_q1", 1.5e-3);

            assertEquals(1.5e-3, rack.getCouplerCurrent("q0_q1"), 1e-6);
            assertEquals(rack.getCurrent(S4G, 1), rack.getCouplerCurrent("q0_q1"));
            assertRefused(
                () -> rack.setCouplerCurrent("q0_q1", 4e-3), ErrorKind.INVALID_INPUT, "the max_current of q0_q1");
        }
    }

    @Test
    void the_controller_reports_its_version_temperature_and_batteries() throws IOException {
        try (Emulator emulator = Emulator.start("spirack"); SpiRack rack = connect(emulator.address())) {
            SpiRack.BatteryVoltages voltages = rack.getBatteryVoltages();

            assertEquals("v1.0", rack.getFirmwareVersion());
            assertEquals(25.0, rack.getTemperature());
            assertEquals(6.0, voltages.positive(), 2e-3);
            assertEquals(-6.0, voltages.negative(), 2e-3);
        }
    }

    @Test
    void a_span_changes_and_keeps_the_value() throws IOException {
        try (Emulator emulator = Emulator.start("spirack"); SpiRack rack = connect(emulator.address())) {
            rack.setVoltage(D5A, 0, 1.5);

            rack.setSpan(D5A, 0, Span.RANGE_2V_BI);

            assertEquals(Span.RANGE_2V_BI, rack.getSpan(D5A, 0));
            assertEquals(1.5, rack.getVoltage(D5A, 0));
            assertEquals(4.0 / (1 << 18), rack.getStepsize(D5A, 0));
            assertEquals(Span.RANGE_MAX_BI, rack.getSpan(S4G, 0));
            assertEquals(0.1 / (1 << 18), rack.getStepsize(S4G, 0));
        }
    }

    @Test
    void a_ramp_takes_its_time() throws IOException {
        try (Emulator emulator = Emulator.start("spirack"); SpiRack rack = connect(emulator.address())) {
            rack.setRamp(D5A, 2, new Ramp(10.0, 0.1));

            long start = System.nanoTime();
            rack.setVoltage(D5A, 2, 3.0);
            long elapsed = TimeUnit.NANOSECONDS.toMillis(System.nanoTime() - start);

            // 3 V at 10 V/s.
            assertTrue(elapsed >= 300 && elapsed < 3000, elapsed + " ms");
            assertEquals(3.0, rack.getVoltage(D5A, 2));
            assertEquals(new Ramp(10.0, 0.1), rack.getRamp(D5A, 2));
            assertNull(rack.getRamp(D5A, 3));
            rack.clearRamp(D5A, 2);
            assertNull(rack.getRamp(D5A, 2));
        }
    }

    @Test
    void a_ramp_is_stopped_while_it_is_under_way() throws Exception {
        try (Emulator emulator = Emulator.start("spirack"); SpiRack rack = connect(emulator.address())) {
            rack.setRamp(S4G, 0, SLOW);
            assertFalse(rack.isRamping());
            // With no ramp under way: the next one is not stopped by it.
            rack.stopRamp();

            long start = System.nanoTime();
            CompletableFuture<Void> ramping = CompletableFuture.runAsync(() -> rack.setCurrent(S4G, 0, 40e-3));
            waitForRamp(rack);
            Thread.sleep(60);
            rack.stopRamp();

            assertStopped(ramping);
            assertTrue(TimeUnit.NANOSECONDS.toMillis(System.nanoTime() - start) < 1000);
            assertFalse(rack.isRamping());
            double current = rack.getCurrent(S4G, 0);
            assertTrue(current > 0 && current < 10e-3, current + " A");
            // The rack is as usable as before.
            rack.clearRamp(S4G, 0);
            rack.setCurrent(S4G, 0, 0);
            assertEquals(0.0, rack.getCurrent(S4G, 0));
        }
    }

    @Test
    void a_rack_that_is_closed_during_a_ramp_still_sees_the_ramp_and_stops_it() throws Exception {
        try (Emulator emulator = Emulator.start("spirack", "--tcp-port", "0")) {
            SpiRack rack = connect(emulator.address());
            rack.setRamp(S4G, 0, SLOW);
            long start = System.nanoTime();
            CompletableFuture<Void> ramping = CompletableFuture.runAsync(() -> rack.setCurrent(S4G, 0, 40e-3));
            waitForRamp(rack);
            CompletableFuture<Double> waiting = CompletableFuture.supplyAsync(() -> rack.getCurrent(S4G, 0));

            rack.close();

            assertTrue(rack.isRamping());
            Thread.sleep(60);
            rack.stopRamp();
            assertStopped(ramping);
            ExecutionException closed = assertThrows(ExecutionException.class, () -> waiting.get(5, TimeUnit.SECONDS));
            assertEquals("the rack is closed", closed.getCause().getMessage());
            assertTrue(TimeUnit.NANOSECONDS.toMillis(System.nanoTime() - start) < 1000);
            assertFalse(rack.isRamping());
            // The port is free once the call has ended.
            try (SpiRack again = connectAgain(emulator.address())) {
                again.addSpiModule(S4G, SpiModuleType.S4G);
                double current = again.getCurrent(S4G, 0);
                assertTrue(current > 0 && current < 20e-3, current + " A");
            }
        }
    }

    @Test
    void a_closed_rack_is_asked_about_its_ramp_while_its_last_call_ends() throws Exception {
        try (Emulator emulator = Emulator.start("spirack", "--tcp-port", "0")) {
            for (int round = 0; round < ROUNDS; round++) {
                SpiRack rack = connectAgain(emulator.address());
                rack.addSpiModule(S4G, SpiModuleType.S4G);
                rack.setRamp(S4G, 0, SLOW);
                CompletableFuture<Void> ramping = CompletableFuture.runAsync(() -> rack.setCurrent(S4G, 0, 40e-3));
                waitForRamp(rack);
                rack.close();

                // The second of these stops the ramp, so the call ends while both are asked.
                CompletableFuture<Void> asking = CompletableFuture.runAsync(() -> {
                    while (!ramping.isDone()) {
                        rack.isRamping();
                        rack.stopRamp();
                    }
                    rack.isRamping();
                    rack.stopRamp();
                });

                asking.get(5, TimeUnit.SECONDS);
                assertTrue(ramping.isCompletedExceptionally());
                assertFalse(rack.isRamping());
            }
        }
    }

    @Test
    void every_dac_goes_to_zero() throws IOException {
        try (Emulator emulator = Emulator.start("spirack"); SpiRack rack = connect(emulator.address())) {
            rack.setCurrent(S4G, 3, -20e-3);
            rack.setVoltage(D5A, 15, 3.5);

            rack.setDacsZero();

            assertEquals(0.0, rack.getCurrent(S4G, 3));
            assertEquals(0.0, rack.getVoltage(D5A, 15));
        }
    }

    @Test
    void a_rack_on_a_socket_keeps_what_it_was_set_to_and_takes_one_connection_at_a_time() throws IOException {
        try (Emulator emulator = Emulator.start("spirack", "--tcp-port", "0")) {
            SpiRack rack = connect(emulator.address());
            rack.setCurrent(S4G, 1, 5e-3);

            assertRefused(
                () -> SpiRack.connect(emulator.address()), ErrorKind.CONNECTION,
                "a rack takes one connection at a time");
            rack.close();
            try (SpiRack again = SpiRack.connect(emulator.address())) {
                again.addSpiModule(S4G, SpiModuleType.S4G);

                assertEquals(5e-3, again.getCurrent(S4G, 1), 1e-6);
            }
        }
    }

    @Test
    void a_set_to_an_address_with_no_module_is_a_protocol_error() throws IOException {
        try (Emulator emulator = Emulator.start("spirack"); SpiRack rack = connect(emulator.address())) {
            rack.addSpiModule(9, SpiModuleType.S4G);

            assertRefused(() -> rack.setCurrent(9, 0, 1e-3), ErrorKind.PROTOCOL, "is an S4g at address 9");
        }
    }

    @Test
    void what_cannot_be_done_is_invalid_input() throws IOException {
        try (Emulator emulator = Emulator.start("spirack"); SpiRack rack = connect(emulator.address())) {
            Map<Runnable, String> refused = Map.of(
                () -> rack.getCurrent(9, 0), "no module was added at address 9",
                () -> rack.setVoltage(D5A, 16, 0), "a D5a has dacs 0 to 15, not 16",
                () -> rack.addSpiModule(S4G, SpiModuleType.S4G), "module 2 was already added, as an S4g",
                () -> rack.setSpan(S4G, 0, Span.RANGE_4V_BI), "is a span of a D5a; module 2 is an S4g",
                () -> rack.setRamp(S4G, 0, new Ramp(0, 1e-3)), "the 'rate' of a ramp is above 0, not 0",
                () -> rack.setCurrent(S4G, 0, Double.NaN), "NaN A is outside the span of dac 0 of module 2");

            refused.forEach((call, text) -> assertRefused(call, ErrorKind.INVALID_INPUT, text));
            assertThrows(NullPointerException.class, () -> rack.addSpiModule(5, null));
            assertThrows(IllegalArgumentException.class, () -> rack.setCurrent(-1, 0, 1e-3));
            assertThrows(IllegalArgumentException.class, () -> rack.setCurrent(S4G, 256, 1e-3));
            assertThrows(NullPointerException.class, () -> rack.setSpan(S4G, 0, null));
            assertThrows(NullPointerException.class, () -> rack.setRamp(S4G, 0, null));
        }
    }

    @Test
    void a_port_that_is_not_there_is_a_connection_error() {
        assertRefused(
            () -> SpiRack.connect("/dev/qrace-control-no-such-port"), ErrorKind.CONNECTION, "qrace-control-no-such-port");
        assertRefused(
            () -> SpiRack.connect("socket://127.0.0.1"), ErrorKind.CONNECTION,
            "cannot connect to 'socket://127.0.0.1'");
    }

    @Test
    void a_closed_rack_is_refused() throws IOException {
        try (Emulator emulator = Emulator.start("spirack")) {
            SpiRack rack = connect(emulator.address());
            rack.close();
            rack.close();

            IllegalStateException closed = assertThrows(IllegalStateException.class, rack::getTemperature);
            assertEquals("the rack is closed", closed.getMessage());
            assertFalse(rack.isRamping());
            rack.stopRamp();
            assertThrows(
                IllegalArgumentException.class, () -> SpiRack.connect(emulator.address(), Duration.ofSeconds(-1)));
        }
    }

    /** Connects to an emulated rack, and says what its two modules are. */
    private static SpiRack connect(String port) {
        SpiRack rack = SpiRack.connect(port, TIMEOUT);
        rack.addSpiModule(S4G, SpiModuleType.S4G);
        rack.addSpiModule(D5A, SpiModuleType.D5A);
        return rack;
    }

    /** Connects to a rack that another connection has just let go of, which takes a moment. */
    private static SpiRack connectAgain(String port) throws InterruptedException {
        for (int attempt = 0;; attempt++) {
            try {
                return SpiRack.connect(port, TIMEOUT);
            } catch (ControlException refusal) {
                if (attempt == 50) {
                    throw refusal;
                }
                Thread.sleep(20);
            }
        }
    }

    /** Waits, five seconds at most, until a call that ramps is under way. */
    private static void waitForRamp(SpiRack rack) throws InterruptedException {
        long start = System.nanoTime();
        while (!rack.isRamping() && System.nanoTime() - start < TimeUnit.SECONDS.toNanos(5)) {
            Thread.sleep(1);
        }
    }

    /** Checks that a ramp to 40 mA on another thread ended because it was stopped. */
    private static void assertStopped(CompletableFuture<Void> ramping) {
        ExecutionException failure = assertThrows(ExecutionException.class, () -> ramping.get(5, TimeUnit.SECONDS));
        ControlException refusal = (ControlException) failure.getCause();
        assertEquals(ErrorKind.STOPPED, refusal.getKind());
        assertTrue(
            refusal.getMessage().contains("the ramp of dac 0 of module 2 to 0.04 A was stopped"),
            refusal.getMessage());
    }

    /** Checks that the library refuses a call, with an error of a kind whose message has a text in it. */
    private static void assertRefused(Runnable call, ErrorKind kind, String text) {
        ControlException refusal = assertThrows(ControlException.class, call::run);
        assertEquals(kind, refusal.getKind(), refusal.getMessage());
        assertTrue(refusal.getMessage().contains(text), refusal.getMessage());
    }
}
