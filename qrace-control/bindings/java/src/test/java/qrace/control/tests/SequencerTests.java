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
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.junit.jupiter.api.Test;
import qrace.control.Acquisition;
import qrace.control.AcquisitionSpec;
import qrace.control.ChannelMap;
import qrace.control.Cluster;
import qrace.control.ErrorKind;
import qrace.control.ModuleParameter;
import qrace.control.ControlException;
import qrace.control.Sequence;
import qrace.control.SequencerStatus;
import qrace.control.Waveform;
import qrace.control.tests.utils.Emulator;

/** Sequencers run one by one, and the settings of a cluster, on an emulated cluster. */
class SequencerTests {
    /** A module that only plays, one that reads, and a slot with none. */
    private static final int QCM_SLOT = 8;
    private static final int QRM_SLOT = 10;
    private static final int EMPTY_SLOT = 7;
    private static final int SEQUENCER = 0;
    private static final int BIN_COUNT = 10;
    private static final Duration TIMEOUT = Duration.ofSeconds(5);
    private static final String PROGRAM = """
              move    0, R0     # bin
              move    10, R1    # bins left
              move    0, R2     # weight
        shot: play    0, 0, 4
              acquire_weighed 0, R0, R2, R2, 100
              add     R0, 1, R0
              wait    1000
              loop    R1, @shot
              stop
        """;
    private static final Map<String, Waveform> WAVEFORMS =
        Map.of("block", new Waveform(Collections.nCopies(4, 0.5), 0));
    private static final Map<String, Waveform> WEIGHTS = Map.of("flat", new Waveform(Collections.nCopies(4, 1.0), 0));
    private static final Map<String, AcquisitionSpec> ACQUISITIONS =
        Map.of("averaged", new AcquisitionSpec(BIN_COUNT, 0), "single", new AcquisitionSpec(1, 1));

    @Test
    void a_sequence_runs_and_its_acquisitions_come_back() throws IOException {
        try (Emulator emulator = startCluster();
                Cluster cluster = Cluster.connect(emulator.address(), TIMEOUT);
                Sequence sequence = makeSequence()) {
            cluster.uploadSequence(QRM_SLOT, SEQUENCER, sequence);
            cluster.armSequencer(QRM_SLOT, SEQUENCER);
            SequencerStatus armed = cluster.getSequencerStatus(QRM_SLOT, SEQUENCER);
            cluster.startSequencer(QRM_SLOT, SEQUENCER);
            SequencerStatus stopped = cluster.waitForSequencer(QRM_SLOT, SEQUENCER, TIMEOUT);
            Map<String, Acquisition> acquisitions = cluster.getAcquisitions(QRM_SLOT, SEQUENCER);
            cluster.stopSequencer(QRM_SLOT, SEQUENCER);
            cluster.checkErrorQueue();

            assertEquals(SequencerStatus.States.ARMED, armed.state());
            assertEquals(SequencerStatus.Statuses.OKAY, armed.status());
            assertEquals(SequencerStatus.States.STOPPED, stopped.state());
            assertEquals(SequencerStatus.Statuses.OKAY, stopped.status());
            assertEquals(List.of(), stopped.errFlags());
            assertEquals(Set.of("averaged", "single"), acquisitions.keySet());
            Acquisition averaged = acquisitions.get("averaged");
            assertEquals(BIN_COUNT, averaged.integrationPath0().size());
            assertEquals(BIN_COUNT, averaged.integrationPath1().size());
            assertEquals(BIN_COUNT, averaged.threshold().size());
            // Nothing is connected to the input: each bin holds one acquisition of silence.
            assertEquals(Collections.nCopies(BIN_COUNT, 1L), averaged.avgCnt());
            assertEquals(0.0, averaged.integrationPath0().get(0).doubleValue());
            // Nothing was acquired into the other, and an empty bin must not read as a measured zero.
            Acquisition single = acquisitions.get("single");
            assertTrue(single.integrationPath0().get(0).isNaN());
            assertEquals(1, single.index());
            assertEquals(new Acquisition.ScopePath(List.of(), false, 0), single.scopePath0());
        }
    }

    @Test
    void every_sequencer_is_started_and_stopped_and_a_scope_kept() throws IOException {
        try (Emulator emulator = startCluster();
                Cluster cluster = Cluster.connect(emulator.address(), TIMEOUT);
                Sequence sequence = makeSequence()) {
            cluster.uploadSequence(QRM_SLOT, SEQUENCER, sequence);
            cluster.armSequencer(QRM_SLOT, SEQUENCER);
            cluster.startAllSequencers();
            cluster.waitForSequencer(QRM_SLOT, SEQUENCER);
            cluster.storeScopeAcquisition(QRM_SLOT, SEQUENCER, "single");
            Map<String, Acquisition> stored = cluster.getAcquisitions(QRM_SLOT, SEQUENCER);
            cluster.deleteAcquisitionData(QRM_SLOT, SEQUENCER);
            Map<String, Acquisition> deleted = cluster.getAcquisitions(QRM_SLOT, SEQUENCER);
            cluster.armSequencer(QRM_SLOT, SEQUENCER);
            cluster.stopAllSequencers();
            SequencerStatus stopped = cluster.getSequencerStatus(QRM_SLOT, SEQUENCER);
            cluster.checkErrorQueue();

            assertEquals(16384, stored.get("single").scopePath0().data().size());
            assertEquals(Collections.nCopies(BIN_COUNT, 0L), deleted.get("averaged").avgCnt());
            assertEquals(SequencerStatus.States.STOPPED, stopped.state());
        }
    }

    @Test
    void a_sequence_needs_only_a_program_and_is_read_from_a_sequence_file() throws IOException {
        Path path = Files.createTempFile("qrace-control", ".json");
        Files.writeString(path, """
            {"program": "stop", "waveforms": {"block": {"data": [0.5, 0.5], "index": 0}}, "weights": {},
             "acquisitions": {"averaged": {"num_bins": 10, "index": 0}, "single": {"num_bins": 1, "index": 1}}}
            """);

        try (Emulator emulator = startCluster();
                Cluster cluster = Cluster.connect(emulator.address(), TIMEOUT);
                Sequence bare = new Sequence("wait 100\nstop");
                Sequence read = Sequence.fromFile(path)) {
            cluster.uploadSequence(QCM_SLOT, SEQUENCER, bare);
            cluster.uploadSequence(QRM_SLOT, SEQUENCER, read);

            assertEquals(Set.of("averaged", "single"), cluster.getAcquisitions(QRM_SLOT, SEQUENCER).keySet());
        } finally {
            Files.delete(path);
        }
    }

    @Test
    void a_sequence_file_that_is_wrong_is_refused() {
        Map<String, String> refused = Map.of(
            "{\"program\": \"stop\", \"waveforms\": {\"a\": {\"data\": []}, \"a\": {\"data\": []}}}",
            "waveforms: 'a' is given twice",
            "{\"program\": \"stop\", \"waveforms\": {\"a\": {\"data\": [], \"indx\": 0}}}",
            "waveforms/a: there is no attribute 'indx'",
            "{\"program\": \"stop\", \"acquisitions\": {\"a\": {\"numBins\": 1}}}",
            "acquisitions/a",
            "[\"stop\"]",
            "expected an object");

        refused.forEach(
            (text, message) -> assertRefused(() -> Sequence.fromJson(text), ErrorKind.INVALID_INPUT, message));
        assertThrows(NullPointerException.class, () -> Sequence.fromJson(null));
    }

    @Test
    void something_that_is_no_sequence_never_exists_and_is_not_uploaded() throws IOException {
        Map<String, Waveform> tooHigh = Map.of("block", new Waveform(List.of(1.5)));

        assertRefused(
            () -> new Sequence(PROGRAM, tooHigh, WEIGHTS, ACQUISITIONS), ErrorKind.INVALID_INPUT, "block");
        assertRefused(() -> new Sequence("wait 100 # µs"), ErrorKind.INVALID_INPUT, "ASCII");
        assertThrows(NullPointerException.class, () -> new Sequence(null));
        assertThrows(NullPointerException.class, () -> new Sequence(PROGRAM, null, WEIGHTS, ACQUISITIONS));
        assertThrows(
            IllegalArgumentException.class,
            () -> new Sequence(PROGRAM, Map.of("block", new Waveform(List.of(0.5), -1)), WEIGHTS, ACQUISITIONS));
        assertThrows(
            IllegalArgumentException.class,
            () -> new Sequence(PROGRAM, WAVEFORMS, WEIGHTS, Map.of("m", new AcquisitionSpec(-1))));
        try (Emulator emulator = startCluster(); Cluster cluster = Cluster.connect(emulator.address(), TIMEOUT)) {
            assertThrows(NullPointerException.class, () -> cluster.uploadSequence(QCM_SLOT, SEQUENCER, null));
            Sequence closed = makeSequence();
            closed.close();
            assertThrows(IllegalStateException.class, () -> cluster.uploadSequence(QCM_SLOT, SEQUENCER, closed));
        }
    }

    @Test
    void a_program_that_does_not_assemble_is_an_instrument_error() throws IOException {
        try (Emulator emulator = startCluster();
                Cluster cluster = Cluster.connect(emulator.address(), TIMEOUT);
                Sequence sequence = new Sequence("jump @nowhere")) {
            assertRefused(() -> cluster.uploadSequence(QCM_SLOT, SEQUENCER, sequence), ErrorKind.INSTRUMENT, "");
        }
    }

    @Test
    void what_a_cluster_does_not_have_is_invalid_input() throws IOException {
        try (Emulator emulator = startCluster(); Cluster cluster = Cluster.connect(emulator.address(), TIMEOUT)) {
            assertRefused(() -> cluster.armSequencer(EMPTY_SLOT, SEQUENCER), ErrorKind.INVALID_INPUT, "slot 7");
            assertRefused(() -> cluster.getAcquisitions(QCM_SLOT, SEQUENCER), ErrorKind.INVALID_INPUT, "");
            assertRefused(() -> cluster.armSequencer(QCM_SLOT, 99), ErrorKind.INSTRUMENT, "index 99");
            assertThrows(IllegalArgumentException.class, () -> cluster.armSequencer(QCM_SLOT, -1));
            IllegalArgumentException refusal = assertThrows(
                IllegalArgumentException.class,
                () -> cluster.waitForSequencer(QCM_SLOT, SEQUENCER, Duration.ZERO));
            assertTrue(refusal.getMessage().contains("timeout"), refusal.getMessage());
        }
    }

    @Test
    void a_sequencer_configuration_is_updated_in_part() throws IOException {
        try (Emulator emulator = startCluster(); Cluster cluster = Cluster.connect(emulator.address(), TIMEOUT)) {
            String before = cluster.getSequencerConfig(QCM_SLOT, 0);

            cluster.updateSequencerConfig(QCM_SLOT, 0, "{\"/seq_proc/sync_en\": true, \"/awg/0/nco/freq_hz\": 5e7}");

            String after = cluster.getSequencerConfig(QCM_SLOT, 0);
            assertTrue(before.contains("\"sync_en\":false"), before);
            assertTrue(after.contains("\"sync_en\":true"), after);
            assertTrue(after.contains("\"freq_hz\":5"), after);
            assertRefused(
                () -> cluster.updateSequencerConfig(QCM_SLOT, 0, "{\"/awg/0/nco/frequency\": 1.0}"),
                ErrorKind.INVALID_INPUT, "has no setting '/awg/0/nco/frequency'");
            assertRefused(() -> cluster.updateSequencerConfig(QCM_SLOT, 0, "[1, 2]"), ErrorKind.INVALID_INPUT, "");
        }
    }

    @Test
    void channel_maps_are_set_and_read_back() throws IOException {
        try (Emulator emulator = startCluster(); Cluster cluster = Cluster.connect(emulator.address(), TIMEOUT)) {
            ChannelMap straight = new ChannelMap(List.of(0), List.of(1));
            ChannelMap none = new ChannelMap(List.of(), List.of());
            ChannelMap crossed = new ChannelMap(List.of(1), List.of(0));

            cluster.setChannelMap(QCM_SLOT, 0, straight);
            assertEquals(straight, cluster.getChannelMap(QCM_SLOT, 0));
            // An empty map disconnects the sequencer.
            cluster.setChannelMap(QCM_SLOT, 0, none);
            assertEquals(none, cluster.getChannelMap(QCM_SLOT, 0));
            cluster.setAcquisitionChannelMap(QRM_SLOT, 0, crossed);
            assertEquals(crossed, cluster.getAcquisitionChannelMap(QRM_SLOT, 0));

            // A module that only plays has no inputs to connect.
            assertRefused(() -> cluster.getAcquisitionChannelMap(QCM_SLOT, 0), ErrorKind.INVALID_INPUT, "");
            assertThrows(NullPointerException.class, () -> cluster.setChannelMap(QCM_SLOT, 0, null));
            ChannelMap below = new ChannelMap(List.of(-1), List.of());
            assertThrows(IllegalArgumentException.class, () -> cluster.setChannelMap(QCM_SLOT, 0, below));
        }
    }

    @Test
    void a_module_parameter_is_set_and_read_back() throws IOException {
        try (Emulator emulator = startCluster(); Cluster cluster = Cluster.connect(emulator.address(), TIMEOUT)) {
            cluster.setModuleParameter(QCM_SLOT, ModuleParameter.DAC_OFFSET, 1, 0.25);
            assertEquals(0.25, cluster.getModuleParameter(QCM_SLOT, ModuleParameter.DAC_OFFSET, 1));
            cluster.setModuleParameter(QRM_SLOT, ModuleParameter.INPUT_GAIN, 0, 6);
            assertEquals(6.0, cluster.getModuleParameter(QRM_SLOT, ModuleParameter.INPUT_GAIN, 0));

            assertRefused(
                () -> cluster.setModuleParameter(QRM_SLOT, ModuleParameter.INPUT_GAIN, 0, 6.5),
                ErrorKind.INVALID_INPUT, "");
            assertThrows(
                IllegalArgumentException.class,
                () -> cluster.getModuleParameter(QCM_SLOT, ModuleParameter.DAC_OFFSET, -1));
            assertThrows(NullPointerException.class, () -> cluster.getModuleParameter(QCM_SLOT, null, 0));
        }
    }

    @Test
    void a_scope_configuration_and_the_reference_source_are_set() throws IOException {
        try (Emulator emulator = startCluster(); Cluster cluster = Cluster.connect(emulator.address(), TIMEOUT)) {
            String config = cluster.getScopeConfig(QRM_SLOT);
            cluster.updateScopeConfig(QRM_SLOT, "{}");

            assertFalse(config.isBlank());
            assertEquals(config, cluster.getScopeConfig(QRM_SLOT));
            assertRefused(() -> cluster.getScopeConfig(QCM_SLOT), ErrorKind.INVALID_INPUT, "");
            cluster.setReferenceSource(false);
            cluster.setReferenceSource(true);
            assertEquals("Qblox", cluster.getIdentity().manufacturer());
        }
    }

    /** Starts an emulated cluster with the two modules above. */
    private static Emulator startCluster() throws IOException {
        return Emulator.startCluster(QCM_SLOT + "=qcm", QRM_SLOT + "=qrm");
    }

    private static Sequence makeSequence() {
        return new Sequence(PROGRAM, WAVEFORMS, WEIGHTS, ACQUISITIONS);
    }

    /** Checks that the library refuses a call, with an error of a kind whose message has a text in it. */
    private static void assertRefused(Runnable call, ErrorKind kind, String text) {
        ControlException refusal = assertThrows(ControlException.class, call::run);
        assertEquals(kind, refusal.getKind(), refusal.getMessage());
        assertTrue(refusal.getMessage().contains(text), refusal.getMessage());
    }
}
