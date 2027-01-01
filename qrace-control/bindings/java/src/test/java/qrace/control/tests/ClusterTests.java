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
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.time.Duration;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Test;
import qrace.control.AcquisitionProtocol;
import qrace.control.AcquisitionResult;
import qrace.control.BinMode;
import qrace.control.Chip;
import qrace.control.Cluster;
import qrace.control.ClusterInstructions;
import qrace.control.ClusterModule;
import qrace.control.CompileOptions;
import qrace.control.Complex;
import qrace.control.ErrorKind;
import qrace.control.ModuleType;
import qrace.control.ControlException;
import qrace.control.TwinOptions;
import qrace.control.Wiring;
import qrace.control.tests.utils.TwoQubits;

class ClusterTests {
    /** A pulse that is read as a point of the IQ plane. */
    private static final String READ_POINT = """
        OPENQASM 3;
        defcalgrammar "openpulse";
        bit point;
        cal {
          port q0_res;
          frame q0_ro = newframe(q0_res, 6.4995e9, 0.0);
          @qrace.clock q0.ro
          frame q0_acquire = newframe(q0_res, 6.4995e9, 0.0);
          play(q0_ro, constant(0.05, 1200ns));
          delay[100ns] q0_acquire;
          point = capture_v1(q0_acquire, 1us);
        }
        """;

    @Test
    void a_cluster_says_what_it_is_and_has() throws IOException {
        try (var twin = TwoQubits.startTwin(); var cluster = Cluster.connect(twin.clusterAddress())) {
            Map<Integer, ClusterModule> modules = cluster.getModules();

            assertEquals("Qblox", cluster.getIdentity().manufacturer());
            assertEquals(Set.of(2, 4, 6), modules.keySet());
            assertEquals(new ClusterModule(4, "cluster_qrm", true), modules.get(4));
        }
    }

    @Test
    void a_program_runs_from_its_start_to_its_bits() throws IOException {
        Map<String, AcquisitionResult> results = runOnTwin(TwoQubits.ONE, 50);

        assertEquals(
            Map.of("c", new AcquisitionResult.Thresholded(
                AcquisitionProtocol.THRESHOLDED_IQ_INTEGRATION, BinMode.APPEND, 50, Collections.nCopies(50, 1.0))),
            results);
    }

    @Test
    void a_run_is_stopped_while_it_is_waited_for() throws Exception {
        ClusterInstructions instructions = TwoQubits.compile(TwoQubits.ONE).clusters().get("cluster");
        ExecutorService threads = Executors.newSingleThreadExecutor();
        try (var twin = TwoQubits.startTwin(); var cluster = Cluster.connect(twin.clusterAddress())) {
            cluster.prepare(instructions);
            cluster.arm(instructions);
            // It runs until the sequencer that it synchronizes with, which is not started.
            cluster.startSequencer(2, 0);
            Future<?> waiting = threads.submit(() -> cluster.waitDone(instructions));
            Thread.sleep(50);

            cluster.stopRun();

            Throwable error = assertThrows(ExecutionException.class, waiting::get).getCause();
            assertEquals(ErrorKind.STOPPED, ((ControlException) error).getKind());
            assertEquals(Set.of("c"), cluster.run(instructions).keySet());
        } finally {
            threads.shutdown();
        }
    }

    @Test
    void two_entangled_qubits_measure_the_same_nearly_always() throws IOException {
        var results = runOnTwin(Files.readString(TwoQubits.FOLDER.resolve("bell.qasm")), 200);

        List<Double> first = getBits(results.get("c[0]"));
        List<Double> second = getBits(results.get("c[1]"));
        int ones = Collections.frequency(first, 1.0);
        int alike = 0;
        for (int run = 0; run < 200; run++) {
            alike += first.get(run).equals(second.get(run)) ? 1 : 0;
        }
        assertTrue(60 <= ones && ones <= 140, ones + " of 200 are 1");
        assertTrue(170 <= alike, alike + " of 200 are alike");
    }

    @Test
    void a_point_of_the_iq_plane_is_a_complex_number() throws IOException {
        List<Complex> points = readPoints();

        assertEquals(20, points.size());
        assertTrue(points.stream().allMatch(point -> Math.hypot(point.real(), point.imaginary()) > 0));
        assertEquals(points, readPoints(), "twins of one seed measure the same");
    }

    @Test
    void runs_asked_for_at_one_time_each_get_the_results_of_their_own_program() throws Exception {
        CompileOptions options = new CompileOptions().withRepetitions(20);
        try (var one = TwoQubits.compile(TwoQubits.ONE, options);
                var zero = TwoQubits.compile(TwoQubits.ONE.replace("x q;", ""), options);
                var twin = TwoQubits.startTwin();
                var cluster = Cluster.connect(twin.clusterAddress());
                ExecutorService threads = Executors.newFixedThreadPool(6)) {
            List<Future<Map<String, AcquisitionResult>>> runs = new ArrayList<>();
            for (int run = 0; run < 6; run++) {
                ClusterInstructions instructions = (run % 2 == 0 ? one : zero).clusters().get("cluster");
                runs.add(threads.submit(() -> cluster.run(instructions)));
            }
            for (int run = 0; run < 6; run++) {
                // Now and then a qubit decays while it is read.
                int ones = Collections.frequency(getBits(runs.get(run).get().get("c")), 1.0);
                assertEquals(run % 2 == 0, ones > 10);
            }
        }
    }

    @Test
    void closing_does_not_wait_for_a_run_which_fails_at_its_next_step() throws Exception {
        try (var compiled = TwoQubits.compile(TwoQubits.ONE);
                var twin = TwoQubits.startTwin();
                ExecutorService threads = Executors.newFixedThreadPool(2)) {
            var cluster = Cluster.connect(twin.clusterAddress());
            Future<Map<String, AcquisitionResult>> run;
            // Whoever holds this lock is a call under way, for which the run waits and closing does not.
            synchronized (cluster) {
                run = threads.submit(() -> cluster.run(compiled.clusters().get("cluster")));
                threads.submit(cluster::close).get(10, TimeUnit.SECONDS);
            }

            var error = assertThrows(ExecutionException.class, run::get);
            assertTrue(error.getCause() instanceof IllegalStateException, error.toString());
        }
    }

    @Test
    void a_run_with_a_wrong_timeout_does_not_touch_the_cluster() throws IOException {
        try (var compiled = TwoQubits.compile(TwoQubits.ONE);
                var twin = TwoQubits.startTwin();
                var cluster = Cluster.connect(twin.clusterAddress())) {
            ClusterInstructions instructions = compiled.clusters().get("cluster");

            assertThrows(IllegalArgumentException.class, () -> cluster.run(instructions, Duration.ZERO));

            var error = assertThrows(ControlException.class, () -> cluster.getResults(instructions));
            assertTrue(error.getMessage().contains("were the instructions prepared?"), error.getMessage());
        }
    }

    @Test
    void a_slot_has_the_module_it_is_told_to() throws IOException {
        TwinOptions options = new TwinOptions().withModules(Map.of(8, ModuleType.QTM));
        try (var twin = TwoQubits.startTwin(options); var cluster = Cluster.connect(twin.clusterAddress())) {
            assertEquals("cluster_qtm", cluster.getModules().get(8).model());
        }
    }

    @Test
    void a_chip_and_its_wiring_are_read_from_toml_and_written_as_json() throws IOException {
        try (var chip = Chip.fromToml(Files.readString(TwoQubits.FOLDER.resolve("chip.toml")));
                var wiring = Wiring.fromToml(Files.readString(TwoQubits.FOLDER.resolve("wiring.toml")))) {
            assertTrue(chip.toJson().contains("\"transmons\""));
            assertTrue(wiring.toJson().contains("\"drives\""));
        }
        assertThrows(ControlException.class, () -> Chip.fromToml("transmons = 3"));
    }

    @Test
    void a_cluster_that_is_closed_or_not_there_is_refused() throws IOException {
        var twin = TwoQubits.startTwin();
        var cluster = Cluster.connect(twin.clusterAddress());
        cluster.close();
        cluster.close();
        assertThrows(IllegalStateException.class, cluster::getIdentity);

        twin.close();
        twin.close();
        var error = assertThrows(
            ControlException.class, () -> Cluster.connect(twin.clusterAddress(), Duration.ofSeconds(1)));
        assertEquals(ErrorKind.CONNECTION, error.getKind());
    }

    @Test
    void what_cannot_be_used_is_refused() {
        for (Duration timeout : List.of(Duration.ZERO, Duration.ofSeconds(-1), Duration.ofDays(50))) {
            assertThrows(IllegalArgumentException.class, () -> Cluster.connect("localhost:1", timeout));
        }
        assertThrows(NullPointerException.class, () -> Cluster.connect(null));
        assertThrows(IllegalArgumentException.class, () -> new TwinOptions().withPort(70_000));
        assertThrows(IllegalArgumentException.class, () -> new TwinOptions().withCluster("cluster\0b"));
        assertThrows(IllegalArgumentException.class, () -> new TwinOptions().withModules(Map.of(-1, ModuleType.QTM)));
    }

    private static List<Complex> readPoints() throws IOException {
        if (runOnTwin(READ_POINT, 20).get("point") instanceof AcquisitionResult.Iq points) {
            return points.values();
        }
        throw new AssertionError("the result has no points");
    }

    private static List<Double> getBits(AcquisitionResult result) {
        if (result instanceof AcquisitionResult.Thresholded bits) {
            return bits.values();
        }
        throw new AssertionError("the result has no bits: " + result);
    }

    /** Runs a program on a twin of the test chip. */
    private static Map<String, AcquisitionResult> runOnTwin(String program, int repetitions) throws IOException {
        try (var compiled = TwoQubits.compile(program, new CompileOptions().withRepetitions(repetitions));
                var twin = TwoQubits.startTwin(new TwinOptions().withSeed(7));
                var cluster = Cluster.connect(twin.clusterAddress())) {
            return cluster.run(compiled.clusters().get("cluster"));
        }
    }
}
