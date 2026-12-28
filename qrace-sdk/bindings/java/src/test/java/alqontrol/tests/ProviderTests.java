// This code is part of alqontrol.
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

package alqontrol.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import alqontrol.AlqontrolException;
import alqontrol.Backend;
import alqontrol.ErrorKind;
import alqontrol.Job;
import alqontrol.JobResult;
import alqontrol.JobStatus;
import alqontrol.Provider;
import alqontrol.QuantumCircuit;
import alqontrol.RunOptions;
import alqontrol.Target;
import alqontrol.Transpiler;
import alqontrol.tests.utils.Circuits;
import alqontrol.tests.utils.StandIn;
import java.io.IOException;
import java.nio.file.Path;
import java.time.Duration;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.AfterAll;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;

class ProviderTests {
    private static final String TOKEN = "app-token";
    private static final Map<String, Long> TEN_SHOTS_OF_A_BELL_PAIR = Map.of("00", 5L, "11", 5L);

    private static StandIn standIn;

    private Provider provider;

    @BeforeAll
    static void startStandIn() throws IOException {
        standIn = new StandIn();
    }

    @AfterAll
    static void stopStandIn() throws IOException {
        standIn.close();
    }

    @BeforeEach
    void openProvider() {
        provider = new Provider(standIn.url(), TOKEN);
    }

    @AfterEach
    void closeProvider() {
        provider.close();
    }

    @Test
    void the_backends_of_a_server_are_listed() {
        List<Backend> backends = provider.backends();

        assertEquals(List.of("sim_3q", "offline"), backends.stream().map(Backend::name).toList());
        assertEquals(List.of(true, false), backends.stream().map(Backend::isOnline).toList());
        Backend simulator = backends.get(0);
        assertEquals(3, simulator.numQubits());
        assertTrue(simulator.isSimulator());
        assertEquals("2026.12.0", simulator.version());
        assertEquals("Three qubits in a row", simulator.description());
    }

    @Test
    void a_circuit_is_fitted_to_a_backend_run_and_counted() throws InterruptedException {
        try (Backend backend = provider.getBackend("sim_3q");
                QuantumCircuit circuit = Circuits.newBellPair();
                Target target = backend.target();
                QuantumCircuit fitted = Transpiler.transpile(circuit, target).circuit();
                Job job = backend.run(fitted, new RunOptions().withShots(100))) {
            assertEquals(JobStatus.DONE, job.waitFor());
            JobResult result = job.result();
            assertEquals(100, result.shots());
            assertEquals(Map.of("00", 50L, "11", 50L), result.getCounts());
        }
    }

    @Test
    void several_circuits_are_one_job() throws InterruptedException {
        try (Backend backend = provider.getBackend("sim_3q");
                QuantumCircuit circuit = Circuits.newBellPair();
                QuantumCircuit measuredTwice = Circuits.newBellPair()) {
            measuredTwice.measureAll();

            JobResult result = backend.run(List.of(circuit, measuredTwice)).result();

            assertEquals(1024, result.shots());
            assertEquals(Map.of("00 00", 512L, "11 11", 512L), result.getCounts(1));
            assertThrows(IndexOutOfBoundsException.class, () -> result.getCounts(2));
        }
    }

    @Test
    void a_job_is_found_by_its_id() throws InterruptedException {
        try (Backend backend = provider.getBackend("sim_3q");
                QuantumCircuit circuit = Circuits.newBellPair();
                Job sent = backend.run(circuit, new RunOptions().withShots(10));
                Job found = provider.job(sent.jobId())) {
            assertEquals(TEN_SHOTS_OF_A_BELL_PAIR, found.result().getCounts());
        }
    }

    @Test
    void a_job_is_cancelled() {
        try (Backend backend = provider.getBackend("sim_3q");
                QuantumCircuit circuit = Circuits.newBellPair();
                Job job = backend.run(circuit)) {
            job.cancel();

            assertEquals(JobStatus.CANCELLED, job.status());
            assertTrue(JobStatus.CANCELLED.isFinal());
            assertRefused(ErrorKind.BACKEND_ERROR, "was cancelled", job::result);
        }
    }

    @Test
    void a_job_that_does_not_end_is_waited_for_no_longer_than_asked() throws InterruptedException {
        try (Job job = provider.job("queued-job")) {
            assertEquals(JobStatus.QUEUED, job.waitFor(Duration.ofMillis(10)));
            assertEquals(JobStatus.QUEUED, job.waitFor(Duration.ZERO));
        }
    }

    @Test
    void waiting_for_a_job_is_interrupted() throws InterruptedException {
        try (Job job = provider.job("queued-job")) {
            Thread waiting = Thread.currentThread();
            Thread interrupting = new Thread(() -> interruptLater(waiting));
            long start = System.nanoTime();
            interrupting.start();

            assertThrows(InterruptedException.class, job::result);

            interrupting.join();
            assertTrue(Duration.ofNanos(System.nanoTime() - start).compareTo(Duration.ofSeconds(10)) < 0);
        }
    }

    @Test
    void a_timeout_below_zero_is_refused() {
        try (Job job = provider.job("queued-job")) {
            assertThrows(IllegalArgumentException.class, () -> job.waitFor(Duration.ofSeconds(-1)));
        }
    }

    @Test
    void a_provider_that_is_closed_is_refused() {
        provider.close();

        assertThrows(IllegalStateException.class, provider::backends);
    }

    @Test
    void what_goes_wrong_has_a_kind_of_its_own() {
        try (Job failed = provider.job("failed-job");
                Backend backend = provider.getBackend("sim_3q");
                QuantumCircuit circuit = Circuits.newBellPair();
                Provider unknown = new Provider(standIn.url(), "another");
                // Nothing listens on port 1.
                Provider unreachable = new Provider("http://127.0.0.1:1")) {
            RunOptions tooMany = new RunOptions().withShots(1_000_001);

            assertRefused(ErrorKind.BACKEND_ERROR, "qubit 0 is not calibrated", failed::result);
            assertRefused(ErrorKind.INVALID_INPUT, "at most 1000000 shots", () -> backend.run(circuit, tooMany));
            assertRefused(ErrorKind.INVALID_INPUT, "the token is not valid", unknown::backends);
            assertRefused(ErrorKind.CONNECTION_ERROR, "", unreachable::backends);
        }
    }

    private static void assertRefused(ErrorKind kind, String message, Executable call) {
        AlqontrolException error = assertThrows(AlqontrolException.class, call);
        assertEquals(kind, error.getKind());
        assertTrue(error.getMessage().contains(message), error.getMessage());
    }

    private static void interruptLater(Thread thread) {
        try {
            Thread.sleep(200);
        } catch (InterruptedException error) {
            return;
        }
        thread.interrupt();
    }

    @Test
    void a_client_with_a_key_sends_jobs_for_its_users() throws InterruptedException {
        try (Provider backendItself = Provider.withKey(standIn.url(), "lab", StandIn.CLIENT_KEY);
                Provider ofAda = backendItself.forUser("ada");
                Provider ofBob = backendItself.forUser("bob");
                Backend backend = ofAda.getBackend("sim_3q");
                QuantumCircuit circuit = Circuits.newBellPair();
                Job job = backend.run(circuit, new RunOptions().withShots(10));
                Job found = ofAda.job(job.jobId())) {
            assertEquals(TEN_SHOTS_OF_A_BELL_PAIR, found.result().getCounts());
            assertThrows(AlqontrolException.class, () -> ofBob.job(job.jobId()));
        }
    }

    @Test
    void a_key_that_cannot_be_read_is_refused() {
        AlqontrolException refused = assertThrows(
            AlqontrolException.class, () -> Provider.withKey(standIn.url(), "lab", Path.of("missing.key")));

        assertEquals(ErrorKind.INVALID_INPUT, refused.getKind());
        assertTrue(refused.getMessage().contains("missing.key"));
    }
}
