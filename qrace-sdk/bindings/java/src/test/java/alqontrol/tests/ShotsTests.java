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
import alqontrol.Counts;
import alqontrol.QuantumCircuit;
import alqontrol.tests.utils.Circuits;
import java.util.Map;
import org.junit.jupiter.api.Test;

/** Counts of what a device measured. */
class ShotsTests {
    @Test
    void shots_are_counted_under_the_keys_of_a_simulation() {
        Map<String, double[]> measured = Map.of("c[0]", new double[] {0, 1, 1}, "c[1]", new double[] {0, 1, 0});
        try (QuantumCircuit circuit = Circuits.newBellPair()) {
            assertEquals(Map.of("00", 1L, "01", 1L, "11", 1L), Counts.fromShots(circuit, measured));
        }
    }

    @Test
    void a_value_that_is_no_bit_is_refused_by_the_name_of_the_bit() {
        Map<String, double[]> measured = Map.of("c[0]", new double[] {Double.NaN}, "c[1]", new double[] {0});
        try (QuantumCircuit circuit = Circuits.newBellPair()) {
            AlqontrolException refusal =
                assertThrows(AlqontrolException.class, () -> Counts.fromShots(circuit, measured));

            assertTrue(refusal.getMessage().contains("the bit 'c[0]' has the value NaN"), refusal.getMessage());
        }
    }
}
