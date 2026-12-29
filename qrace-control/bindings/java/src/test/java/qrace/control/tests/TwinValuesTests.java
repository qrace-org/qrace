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
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;
import qrace.control.Chip;
import qrace.control.ChipValues;
import qrace.control.ChipValues.Coupler;
import qrace.control.ChipValues.PhaseDirection;
import qrace.control.ChipValues.Resonator;
import qrace.control.ChipValues.Transmon;
import qrace.control.Cluster;
import qrace.control.ErrorKind;
import qrace.control.OtherCluster;
import qrace.control.ControlException;
import qrace.control.Twin;
import qrace.control.TwinOptions;
import qrace.control.Wiring;
import qrace.control.WiringValues;
import qrace.control.WiringValues.BiasLine;
import qrace.control.WiringValues.Connector;
import qrace.control.WiringValues.Crosstalk;
import qrace.control.WiringValues.Feedline;
import qrace.control.WiringValues.FluxLine;
import qrace.control.tests.utils.TwoQubits;

/** The twin: a chip and a wiring made of values, and a twin of several clusters. */
class TwinValuesTests {
    private static final int QRM_SLOT = 4;
    private static final Transmon TRANSMON = new Transmon(4.8e9, -230e6, 25e6, 60e-6, 50e-6);
    private static final Transmon AHEAD =
        new Transmon(5.1e9, -230e6, 25e6, 60e-6, 50e-6, PhaseDirection.AHEAD, 0, 0);
    private static final Resonator RESONATOR = new Resonator(6.5e9, -1e6, 6.502e9, 0.5, 1e6, 2e4);
    private static final Resonator OTHER_RESONATOR = new Resonator(6.7e9, -1e6, 6.502e9, 0.5, 1e6, 2e4);
    private static final Coupler COUPLER =
        new Coupler(List.of("q0", "q1"), 7.3e9, -75e6, List.of(77e6, 80e6), 0.25);
    private static final ChipValues CHIP = new ChipValues(
        named("q0", TRANSMON, "q1", AHEAD), named("q0", RESONATOR, "q1", OTHER_RESONATOR))
        .withCouplers(Map.of("q0_q1", COUPLER))
        .withNoiseSeed(7);
    private static final Connector READOUT = new Connector("cluster", QRM_SLOT, 0);
    private static final Map<String, Connector> DRIVES =
        named("q0", new Connector("cluster", 2, 0), "q1", new Connector("cluster", 2, 1));
    private static final WiringValues WIRING = new WiringValues(
        DRIVES, List.of(new Feedline(List.of("q0", "q1"), new Connector("cluster", QRM_SLOT, 0, -20), READOUT)));

    @Test
    void a_chip_made_of_values_has_what_it_was_given_and_what_was_left_out() {
        try (Chip chip = new Chip(CHIP)) {
            ChipValues values = chip.getValues();

            assertEquals(List.of("q0", "q1"), List.copyOf(values.transmons().keySet()));
            assertEquals(AHEAD, values.transmons().get("q1"));
            assertEquals(PhaseDirection.BEHIND, values.transmons().get("q0").phaseDirection());
            assertEquals(0.0, values.transmons().get("q0").residualPopulation());
            assertEquals(RESONATOR, values.resonators().get("q0"));
            assertEquals(COUPLER, values.couplers().get("q0_q1"));
            assertNull(values.couplers().get("q0_q1").t1());
            assertEquals(Long.valueOf(7), values.noiseSeed());
            assertEquals(CHIP.withStaticZz(true), values);
        }
    }

    @Test
    void a_wiring_made_of_values_has_what_it_was_given_and_what_was_left_out() {
        WiringValues given = WIRING
            .withBiases(Map.of("q0_q1", new BiasLine("spi", 4, 1)))
            .withFluxes(Map.of("q0_q1", new FluxLine(new Connector("cluster", 6, 0))))
            .withCrosstalk(List.of(new Crosstalk("q0", "q1", 0.01)))
            .withSynq(List.of("cluster", "readout"));

        try (Wiring wiring = new Wiring(given)) {
            WiringValues values = wiring.getValues();

            assertEquals(new Connector("cluster", 2, 1, 0), values.drives().get("q1"));
            assertEquals(-20.0, values.feedlines().get(0).source().gain());
            assertEquals(0, values.feedlines().get(0).delay());
            assertEquals(6, values.fluxes().get("q0_q1").port().slot());
            assertNull(values.fluxes().get("q0_q1").mixerFrequency());
            assertEquals(List.of(new Crosstalk("q0", "q1", 0.01, 0)), values.crosstalk());
            assertEquals(given, values);
        }
    }

    @Test
    void a_chip_and_a_wiring_made_of_the_values_of_those_read_are_the_same() throws IOException {
        try (Chip chip = Chip.fromFile(TwoQubits.FOLDER.resolve("chip.toml"));
                Wiring wiring = Wiring.fromFile(TwoQubits.FOLDER.resolve("wiring.toml"));
                Chip chipCopy = new Chip(chip.getValues());
                Wiring wiringCopy = new Wiring(wiring.getValues())) {
            assertEquals(chip.toJson(), chipCopy.toJson());
            assertEquals(wiring.toJson(), wiringCopy.toJson());
            assertFalse(chip.getValues().couplers().isEmpty());
        }
    }

    @Test
    void a_chip_or_a_wiring_with_a_wrong_value_is_never_made() {
        Transmon slow = new Transmon(4.8e9, -230e6, 25e6, 60e-6, 1);
        Map<String, Connector> nowhere = new LinkedHashMap<>();
        nowhere.put("q0", null);

        ControlException refusal = assertThrows(
            ControlException.class,
            () -> new Chip(new ChipValues(Map.of("q0", slow), Map.of("q0", RESONATOR))));
        assertEquals(ErrorKind.INVALID_INPUT, refusal.getKind());
        assertTrue(refusal.getMessage().contains("t2"), refusal.getMessage());
        assertThrows(NullPointerException.class, () -> new Chip((ChipValues) null));
        assertThrows(NullPointerException.class, () -> new ChipValues(null, Map.of()));
        assertThrows(NullPointerException.class, () -> new WiringValues(nowhere, List.of()));
        assertThrows(IllegalArgumentException.class, () -> new Connector("cluster", -1, 0));
        assertThrows(IllegalArgumentException.class, () -> new Chip(CHIP.withFluxPhaseBins(-1)));
        assertThrows(NullPointerException.class, () -> new Transmon(4.8e9, -230e6, 25e6, 60e-6, 50e-6, null, 0, 0));
    }

    @Test
    void a_twin_of_two_clusters_listens_on_each() {
        Connector source = new Connector("readout", QRM_SLOT, 0, -20);
        Connector sink = new Connector("readout", QRM_SLOT, 0);
        WiringValues split = new WiringValues(DRIVES, List.of(new Feedline(List.of("q0", "q1"), source, sink)))
            .withSynq(List.of("cluster", "readout"));
        TwinOptions options = new TwinOptions().withOtherClusters(Map.of("readout", new OtherCluster()));

        try (Chip chip = new Chip(CHIP.withCouplers(Map.of()));
                Wiring wiring = new Wiring(split);
                Twin twin = Twin.start(chip, wiring, options);
                Cluster cluster = Cluster.connect(twin.clusterAddress());
                Cluster readout = Cluster.connect(twin.otherClusterAddresses().get("readout"))) {
            assertEquals(List.of("readout"), List.copyOf(twin.otherClusterAddresses().keySet()));
            assertFalse(cluster.getModules().containsKey(QRM_SLOT));
            assertTrue(readout.getModules().containsKey(QRM_SLOT));
        }
    }

    @Test
    void a_twin_answers_the_identity_it_is_told_to() throws IOException {
        String idn = "Qblox,Cluster MM,00015_2320_004,fwVersion=0.11.1";

        try (Twin twin = TwoQubits.startTwin(new TwinOptions().withIdn(idn));
                Cluster cluster = Cluster.connect(twin.clusterAddress())) {
            assertEquals("00015_2320_004", cluster.getIdentity().serial());
            assertEquals(Map.of(), twin.otherClusterAddresses());
        }
    }

    @Test
    void a_further_cluster_with_a_value_it_does_not_have_is_refused() {
        Map<String, OtherCluster> unnamed = new LinkedHashMap<>();
        unnamed.put("readout", null);

        assertThrows(IllegalArgumentException.class, () -> new OtherCluster(-1, Map.of()));
        assertThrows(NullPointerException.class, () -> new TwinOptions().withOtherClusters(unnamed));
        assertThrows(NullPointerException.class, () -> new TwinOptions().withOtherClusters(null));
    }

    /** A map of two values that keeps their order. */
    private static <T> Map<String, T> named(String first, T one, String second, T other) {
        Map<String, T> values = new LinkedHashMap<>();
        values.put(first, one);
        values.put(second, other);
        return values;
    }
}
