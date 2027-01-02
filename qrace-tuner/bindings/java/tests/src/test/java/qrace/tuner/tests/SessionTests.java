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

package qrace.tuner.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.CompletionException;
import java.util.concurrent.CountDownLatch;
import java.util.regex.Pattern;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;
import org.junit.jupiter.api.io.TempDir;
import qrace.tuner.ComplexVariable;
import qrace.tuner.Dataset;
import qrace.tuner.DeviceState;
import qrace.tuner.ErrorKind;
import qrace.tuner.Limits;
import qrace.tuner.NodeRun;
import qrace.tuner.TunerException;
import qrace.tuner.Session;
import qrace.tuner.SessionOptions;
import qrace.tuner.SpiConfig;
import qrace.tuner.tests.utils.Outputs;
import qrace.tuner.tests.utils.TwoTransmons;

class SessionTests {
    private static final String RESONATOR = "resonator_spectroscopy";
    private static final String QUBIT = "qubit_01_spectroscopy";
    private static final String RABI = "rabi_oscillations";

    /** The coupler's CZ, in a seed file. */
    private static final Pattern CZ_IN_SEED =
        Pattern.compile("full_name = \"q06_q07\"[^\\[]*cz_pulse_duration_constant = ");

    /** Where no cluster listens. */
    private static final String NOWHERE = "127.0.0.1:1";

    @Test
    void a_qubit_is_tuned_and_each_node_is_told_as_it_starts_and_as_it_ends() throws IOException {
        try (var chip = new TwoTransmons(); var session = chip.openSession()) {
            List<String> told = new ArrayList<>();

            List<NodeRun> runs = session.tune(RABI, progress -> {
                assertEquals(List.of("q06"), progress.elements());
                told.add((progress.run() == null ? "start " : "end ") + progress.node());
            });

            assertEquals(List.of(RESONATOR, QUBIT, RABI), getNodes(runs));
            assertEquals(
                List.of(
                    "start " + RESONATOR, "end " + RESONATOR,
                    "start " + QUBIT, "end " + QUBIT,
                    "start " + RABI, "end " + RABI),
                told);
            assertEquals(4.8e9, runs.get(1).fits().get("q06").get("frequency").value(), 1e6);
            runs.forEach(run -> assertEquals(Map.of(), run.failures()));
            try (DeviceState state = session.getDeviceState()) {
                assertTrue(state.toJson().contains("\"" + RABI + "\":\"calibrated\""), state.toJson());
            }
            assertTrue(session.getDeviceFile().contains("defcal"));
        }
    }

    @Test
    void what_a_node_measured_is_complex_with_a_value_for_each_point_of_its_axes() throws IOException {
        try (var chip = new TwoTransmons(); var session = chip.openSession()) {
            Dataset dataset = session.runNode(RESONATOR).dataset();

            var variable = assertInstanceOf(ComplexVariable.class, dataset.variables().get("yq06"));
            int pointCount = variable.shape().stream().reduce(1, (product, length) -> product * length);
            assertEquals(pointCount, variable.values().size());
            assertEquals(
                variable.axes().stream().map(axis -> dataset.axes().get(axis).values().size()).toList(),
                variable.shape());
            assertTrue(variable.values().stream().anyMatch(value -> value.imaginary() != 0));
        }
    }

    @Test
    void a_session_starts_from_what_an_earlier_one_found() throws IOException {
        try (var chip = new TwoTransmons(); var start = tuneResonator(chip)) {
            try (var session = Session.open(chip.getOptions().withStart(start))) {
                assertEquals(List.of(QUBIT), getNodes(session.tune(QUBIT)));
            }
        }
    }

    @Test
    void nodes_run_in_the_order_given() throws IOException {
        try (var chip = new TwoTransmons(); var session = chip.openSession()) {
            var nodes = List.of(RESONATOR, QUBIT, RESONATOR);

            assertEquals(nodes, getNodes(session.runNodes(nodes)));
        }
    }

    @Test
    void a_node_runs_after_those_it_is_told_to() throws IOException {
        try (var chip = new TwoTransmons();
                var session = Session.open(chip.getOptions().withDependsOn(Map.of(QUBIT, List.of())))) {
            assertEquals(List.of(QUBIT), getNodes(session.tune(QUBIT)));
        }
    }

    @Test
    void options_keep_the_nodes_they_were_given() throws IOException {
        List<String> nodes = new ArrayList<>();
        try (var chip = new TwoTransmons()) {
            SessionOptions options = chip.getOptions().withDependsOn(Map.of(QUBIT, nodes));
            nodes.add(RESONATOR);

            try (var session = Session.open(options)) {
                assertEquals(List.of(QUBIT), getNodes(session.tune(QUBIT)));
            }
        }
    }

    @Test
    void a_tune_is_stopped_by_the_function_it_tells_and_the_session_goes_on() throws IOException {
        try (var chip = new TwoTransmons(); var session = chip.openSession()) {
            assertFails(ErrorKind.STOPPED, () -> session.tune(RABI, progress -> session.stop()));

            assertTrue(session.runNode(RESONATOR).fits().containsKey("q06"));
        }
    }

    @Test
    void a_tune_is_stopped_from_another_thread() throws Exception {
        try (var chip = new TwoTransmons(); var session = chip.openSession()) {
            var isStarted = new CountDownLatch(1);
            var tuning = CompletableFuture.runAsync(() -> session.tune(RABI, progress -> isStarted.countDown()));
            isStarted.await();

            session.stop();

            assertStopped(tuning);
        }
    }

    @Test
    void a_node_of_couplers_that_runs_alone_is_stopped_at_once() throws Exception {
        try (var chip = new TwoTransmons(); var session = chip.openCouplerSession()) {
            session.tune(RESONATOR);
            var running = CompletableFuture.runAsync(() -> session.runNode("resonator_spectroscopy_vs_current"));
            Thread.sleep(1000);

            Duration duration = measure(session::stop);

            assertTrue(duration.toMillis() < 100, "stop took " + duration);
            assertStopped(running);
        }
    }

    @Test
    void what_the_function_a_tune_tells_throws_ends_the_tune() throws IOException {
        try (var chip = new TwoTransmons(); var session = chip.openSession()) {
            var enough = new ArithmeticException("enough");

            var error = assertThrows(ArithmeticException.class, () -> session.tune(RABI, progress -> {
                throw enough;
            }));

            assertSame(enough, error);
            assertTrue(session.runNode(RESONATOR).fits().containsKey("q06"));
        }
    }

    @Test
    void a_tune_that_is_left_early_has_run_its_node_in_hand(@TempDir Path output) throws IOException {
        try (var chip = new TwoTransmons(); var session = Session.open(chip.getOptions().withOutput(output))) {
            assertThrows(ArithmeticException.class, () -> session.tune(RABI, progress -> {
                throw new ArithmeticException();
            }));

            assertEquals(1, Outputs.findDatasets(output).size());
        }
    }

    @Test
    void a_call_from_the_function_a_tune_tells_is_refused_at_once() throws IOException {
        try (var chip = new TwoTransmons(); var session = chip.openSession()) {
            List<NodeRun> runs = session.tune(RESONATOR, progress -> {
                assertInTune(() -> session.runNode(RESONATOR));
                assertInTune(() -> session.tune(RESONATOR));
                assertInTune(session::getDeviceState);
            });

            assertEquals(1, runs.size());
        }
    }

    @Test
    void calls_of_two_threads_wait_for_each_other() throws IOException {
        try (var chip = new TwoTransmons(); var session = chip.openSession()) {
            var first = CompletableFuture.supplyAsync(() -> session.runNode(RESONATOR));
            var second = CompletableFuture.supplyAsync(() -> session.runNode(RESONATOR));

            assertTrue(first.join().fits().containsKey("q06"));
            assertTrue(second.join().fits().containsKey("q06"));
        }
    }

    @Test
    void a_node_that_is_not_known_is_refused_saying_so() throws IOException {
        try (var chip = new TwoTransmons(); var session = chip.openSession()) {
            var error = assertFails(ErrorKind.INVALID_INPUT, () -> session.tune("rabi"));

            assertTrue(error.getMessage().contains("rabi"), error.getMessage());
        }
    }

    @Test
    void a_cluster_that_is_not_there_is_a_connection_error() throws IOException {
        SessionOptions options = TwoTransmons.getOptions(NOWHERE, "q06");

        assertFails(ErrorKind.CONNECTION, () -> Session.open(options));
    }

    @Test
    void a_tune_is_stopped_as_its_session_is_closed() throws IOException {
        try (var chip = new TwoTransmons()) {
            Session session = chip.openSession();
            Set<String> nodes = new HashSet<>();

            assertFails(ErrorKind.STOPPED, () -> session.tune(RABI, progress -> {
                nodes.add(progress.node());
                session.close();
            }));

            assertEquals(Set.of(RESONATOR), nodes);
        }
    }

    @Test
    void a_closed_session_is_refused_and_closing_it_again_does_nothing() throws IOException {
        try (var chip = new TwoTransmons()) {
            Session session = chip.openSession();
            session.close();

            assertThrows(IllegalStateException.class, () -> session.runNode(RESONATOR));
            assertThrows(IllegalStateException.class, session::stop);
            session.close();
        }
    }

    /** Java closes a session once nothing holds it, and a session that is closed stops its tune. */
    @Test
    void a_session_that_nothing_else_holds_goes_through_its_tune() throws IOException {
        try (var chip = new TwoTransmons()) {
            List<NodeRun> runs = chip.openSession().tune(RABI, progress -> collectGarbage());

            assertEquals(List.of(RESONATOR, QUBIT, RABI), getNodes(runs));
        }
    }

    @Test
    void an_argument_that_cannot_be_used_is_refused_by_its_name() throws IOException {
        SessionOptions options = TwoTransmons.getOptions(NOWHERE, "q06");
        try (var spiConfig = SpiConfig.fromFile(Path.of("spi_config.toml"))) {
            assertRefused("qubits", () -> TwoTransmons.getOptions(NOWHERE, "q\0"));
            assertRefused("clusters", () -> TwoTransmons.getOptions("\0", "q06"));
            assertRefused("deviceConfig", () -> new SessionOptions(List.of(), null, null, Map.of()));
            assertRefused("nodeConfig", () -> options.withNodeConfig(null));
            assertRefused("couplers", () -> options.withCouplers(null, spiConfig, "socket://localhost:1"));
            assertRefused("spiConfig", () -> options.withCouplers(List.of(), null, "socket://localhost:1"));
            assertRefused("spiPort", () -> options.withCouplers(List.of(), spiConfig, null));
            assertRefused("start", () -> options.withStart(null));
            assertRefused("output", () -> options.withOutput(null));
            assertRefused("timeout", () -> options.withTimeout(Duration.ZERO));
            assertRefused("timeout", () -> options.withTimeout(Duration.ofDays(50)));
            assertRefused("limits", () -> options.withLimits(null));
            assertRefused("dependsOn", () -> options.withDependsOn(Map.of("t1", List.of("\0"))));
        }
    }

    @Test
    void a_program_and_a_current_beyond_a_limit_fail_before_they_are_played_or_set() throws IOException {
        try (var chip = new TwoTransmons()) {
            NodeRun within = runLimited(chip, "readout = 1.0", "readout = 1.0", RESONATOR);
            var program = assertFails(
                ErrorKind.INVALID_INPUT, () -> runLimited(chip, "readout = 1.0", "readout = 0.01", RESONATOR));
            var current = assertFails(
                ErrorKind.INVALID_INPUT,
                () -> runLimited(
                    chip, "max_current = 3e-3", "max_current = 1e-6", "resonator_spectroscopy_vs_current"));

            assertEquals(Map.of(), within.failures());
            assertTrue(program.getMessage().contains("max_amplitude"), program.getMessage());
            assertTrue(current.getMessage().contains("max_current"), current.getMessage());
        }
    }

    @Test
    void a_cz_is_tuned_and_the_seed_file_of_the_backend_holds_it() throws IOException {
        try (var chip = new TwoTransmons(); var session = chip.openCouplerSession()) {
            List<NodeRun> runs = session.tune("cz_local_phases");

            NodeRun last = runs.get(runs.size() - 1);
            assertEquals("cz_local_phases", last.node());
            assertEquals(Map.of(), last.failures());
            assertTrue(session.getDeviceFile().contains("defcal cz"));
            try (DeviceState state = session.getDeviceState()) {
                String seed = state.toCalibrationSeed();
                assertTrue(CZ_IN_SEED.matcher(seed).find(), seed);
            }
        }
    }

    /** Runs a node on the chip's limits, with one of them replaced by a lower one. */
    private static NodeRun runLimited(TwoTransmons chip, String limit, String lower, String node) throws IOException {
        String text = Files.readString(Path.of("limits.toml")).replace(limit, lower);
        try (var limits = Limits.fromToml(text);
                var session = Session.open(chip.getCouplerOptions().withLimits(limits))) {
            return session.runNode(node);
        }
    }

    private static DeviceState tuneResonator(TwoTransmons chip) throws IOException {
        try (var session = chip.openSession()) {
            session.tune(RESONATOR);
            return session.getDeviceState();
        }
    }

    private static List<String> getNodes(List<NodeRun> runs) {
        return runs.stream().map(NodeRun::node).toList();
    }

    private static Duration measure(Runnable call) {
        long start = System.nanoTime();
        call.run();
        return Duration.ofNanos(System.nanoTime() - start);
    }

    /** Gives Java the time to free what nothing holds, which it does on a thread of its own. */
    private static void collectGarbage() {
        System.gc();
        try {
            Thread.sleep(100);
        } catch (InterruptedException error) {
            throw new IllegalStateException(error);
        }
    }

    private static TunerException assertFails(ErrorKind kind, Executable call) {
        var error = assertThrows(TunerException.class, call);
        assertEquals(kind, error.getKind(), error.getMessage());
        return error;
    }

    private static void assertInTune(Executable call) {
        Duration duration = measure(() -> {
            var error = assertFails(ErrorKind.INVALID_INPUT, call);
            assertTrue(error.getMessage().contains("in a tune"), error.getMessage());
        });
        assertTrue(duration.toMillis() < 1000, "it took " + duration);
    }

    private static void assertStopped(CompletableFuture<Void> running) {
        var error = assertThrows(CompletionException.class, running::join);
        var cause = assertInstanceOf(TunerException.class, error.getCause());
        assertEquals(ErrorKind.STOPPED, cause.getKind());
    }

    private static void assertRefused(String name, Executable call) {
        var error = assertThrows(RuntimeException.class, call);
        assertTrue(error.getMessage().contains(name), error.getMessage());
    }
}
