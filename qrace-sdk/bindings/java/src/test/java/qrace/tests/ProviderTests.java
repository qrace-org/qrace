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

package qrace.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import qrace.QraceException;
import qrace.Backend;
import qrace.Complex;
import qrace.ErrorKind;
import qrace.Job;
import qrace.JobData;
import qrace.JobResult;
import qrace.JobStatus;
import qrace.MeasLevel;
import qrace.MeasReturnType;
import qrace.Measurement;
import qrace.Provider;
import qrace.QuantumCircuit;
import qrace.RunOptions;
import qrace.Target;
import qrace.Transpiler;
import qrace.tests.utils.Circuits;
import qrace.tests.utils.StandIn;
import java.io.IOException;
import java.nio.file.Path;
import java.time.Duration;
import java.util.List;
import java.util.Map;
import java.util.OptionalDouble;
import org.junit.jupiter.api.AfterAll;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;
import org.junit.jupiter.api.io.TempDir;

class ProviderTests {
    private static final String TOKEN = "app-token";
    private static final Map<String, Long> TEN_SHOTS_OF_A_BELL_PAIR = Map.of("00", 5L, "11", 5L);
    private static final List<List<Complex>> SIGNALS = List.of(
        List.of(new Complex(0, 0.5), new Complex(1, 0.5), new Complex(2, 0.5), new Complex(3, 0.5)),
        List.of(new Complex(0, 1.5), new Complex(1, 1.5), new Complex(2, 1.5), new Complex(3, 1.5)));
    private static final List<List<Complex>> POINTS_OF_TWO_SHOTS = List.of(
        List.of(new Complex(-1, 0.5), new Complex(1, 0.5)),
        List.of(new Complex(-1, 1.5), new Complex(1, 1.5)));

    private static StandIn standIn;

    @TempDir
    private Path folder;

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
        assertEquals("2027.1.0-rc.4", simulator.version());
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
            assertRefused(ErrorKind.INVALID_INPUT, "there is no circuit 2", () -> result.getCounts(2));
            assertThrows(IllegalArgumentException.class, () -> result.getCounts(-1));
        }
    }

    @Test
    void the_bits_of_each_shot_come_in_order() throws InterruptedException {
        try (JobResult result = runBellPair(new RunOptions().withShots(3)).result()) {
            assertEquals(MeasLevel.CLASSIFIED, result.measLevel());
            assertEquals(List.of("00", "11", "00"), result.getMemory());
            assertRefused(ErrorKind.INVALID_INPUT, "levels 0 and 1 only", result::getPoints);
        }
    }

    @Test
    void the_points_of_each_measured_bit_are_read() throws InterruptedException {
        RunOptions options = new RunOptions().withShots(2).withMeasLevel(MeasLevel.KERNELED);
        try (JobResult single = runBellPair(options).result();
                JobResult average = runBellPair(options.withMeasReturn(MeasReturnType.AVERAGE)).result()) {
            List<List<Complex>> means = List.of(List.of(new Complex(0, 0.5)), List.of(new Complex(0, 1.5)));

            assertEquals(MeasLevel.KERNELED, single.measLevel());
            assertEquals(POINTS_OF_TWO_SHOTS, single.getPoints());
            assertEquals(means, average.getPoints());
            assertRefused(ErrorKind.INVALID_INPUT, "level 2 only", single::getCounts);
        }
    }

    @Test
    void the_signal_is_read() throws InterruptedException {
        RunOptions options = new RunOptions().withShots(2).withMeasLevel(MeasLevel.RAW);
        try (JobResult result = runBellPair(options).result()) {
            assertEquals(MeasLevel.RAW, result.measLevel());
            assertEquals(SIGNALS, result.getPoints());
        }
    }

    @Test
    void the_data_of_a_job_are_saved_and_read() throws InterruptedException {
        Path file = folder.resolve("job.npz");
        Job job = runBellPair(new RunOptions().withShots(2).withMeasLevel(MeasLevel.RAW));

        job.saveData(file);

        try (JobData saved = JobData.read(file); JobData asked = job.data()) {
            for (JobData data : List.of(saved, asked)) {
                assertEquals(job.jobId(), data.jobId());
                assertEquals(2, data.shots());
                assertEquals(MeasLevel.RAW, data.measLevel());
                assertEquals(MeasReturnType.AVERAGE, data.measReturn());
                assertEquals(2, data.measurements().size());
                Measurement second = data.measurements().get(1);
                assertEquals(List.of(0, 7, 1), List.of(second.circuit(), second.qubit(), second.clbit()));
                assertEquals(OptionalDouble.of(50e6), second.frequency());
                assertEquals(OptionalDouble.of(2e-6), second.start());
                assertEquals(SIGNALS.get(1), second.points());
            }
        }
    }

    @Test
    void the_points_behind_the_bits_are_in_the_data() throws InterruptedException {
        try (JobData data = runBellPair(new RunOptions().withShots(2)).data()) {
            assertEquals(MeasLevel.CLASSIFIED, data.measLevel());
            Measurement first = data.measurements().get(0);
            assertEquals(POINTS_OF_TWO_SHOTS.get(0), first.points());
            assertEquals(OptionalDouble.empty(), first.frequency());
            assertEquals(OptionalDouble.empty(), first.start());
        }
    }

    @Test
    void a_level_or_a_file_that_there_is_not_is_refused() {
        RunOptions everySignal = new RunOptions().withMeasLevel(MeasLevel.RAW).withMeasReturn(MeasReturnType.SINGLE);

        assertRefused(ErrorKind.INVALID_INPUT, "mean", () -> runBellPair(everySignal));
        QraceException refusal =
            assertThrows(QraceException.class, () -> JobData.read(folder.resolve("nowhere.npz")));
        assertTrue(refusal.getMessage().contains("nowhere.npz"), refusal.getMessage());
    }

    @Test
    void a_result_and_data_that_are_closed_are_refused() throws InterruptedException {
        Job job = runBellPair(new RunOptions().withShots(2));
        JobResult result = job.result();
        JobData data = job.data();
        Measurement first = data.measurements().get(0);

        result.close();
        data.close();

        assertThrows(IllegalStateException.class, result::getCounts);
        assertThrows(IllegalStateException.class, first::points);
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

    private Job runBellPair(RunOptions options) {
        try (Backend backend = provider.getBackend("sim_3q"); QuantumCircuit circuit = Circuits.newBellPair()) {
            return backend.run(circuit, options);
        }
    }

    private static void assertRefused(ErrorKind kind, String message, Executable call) {
        QraceException error = assertThrows(QraceException.class, call);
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
            assertThrows(QraceException.class, () -> ofBob.job(job.jobId()));
        }
    }

    @Test
    void a_key_that_cannot_be_read_is_refused() {
        QraceException refused = assertThrows(
            QraceException.class, () -> Provider.withKey(standIn.url(), "lab", Path.of("missing.key")));

        assertEquals(ErrorKind.INVALID_INPUT, refused.getKind());
        assertTrue(refused.getMessage().contains("missing.key"));
    }
}
