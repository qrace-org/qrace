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

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import alqontrol.AlqontrolException;
import alqontrol.Complex;
import alqontrol.Counts;
import alqontrol.ErrorKind;
import alqontrol.LocalNoise;
import alqontrol.NoiseModel;
import alqontrol.PauliTerm;
import alqontrol.QuantumCircuit;
import alqontrol.SimulationOptions;
import alqontrol.SimulationResult;
import alqontrol.Simulator;
import alqontrol.SparsePauliOp;
import alqontrol.Statevector;
import alqontrol.tests.utils.Circuits;
import alqontrol.tests.utils.Threads;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;

/** Simulations, states and observables. */
class SimulationTests {
    private static final SimulationOptions LONG_RUN = new SimulationOptions()
        .withShots(5_000_000)
        .withSeed(1)
        .withNoise(new NoiseModel().withBitFlip(0.01));

    @Test
    void a_bell_pair_is_measured_alike_and_a_seed_gives_the_same_counts_again() {
        try (QuantumCircuit circuit = Circuits.newBellPair()) {
            SimulationOptions options = new SimulationOptions().withShots(1000);

            SimulationResult result = Simulator.simulate(circuit, options);
            SimulationResult again = Simulator.simulate(circuit, options.withSeed(result.seed()));

            Map<String, Long> counts = result.getCounts();
            assertEquals(Set.of("00", "11"), counts.keySet());
            assertEquals(1000, counts.get("00") + counts.get("11"));
            assertEquals(1000, result.shots());
            assertEquals(counts, again.getCounts());
        }
    }

    @Test
    void a_simulation_without_options_has_1024_shots() {
        try (QuantumCircuit circuit = Circuits.newBellPair()) {
            assertEquals(1024, Simulator.simulate(circuit).shots());
        }
    }

    @Test
    void any_seed_there_is_can_be_given() {
        try (QuantumCircuit circuit = Circuits.newBellPair()) {
            SimulationOptions options = new SimulationOptions().withShots(10).withSeed(-1);

            assertEquals(-1, Simulator.simulate(circuit, options).seed());
        }
    }

    @Test
    void noise_is_in_what_is_counted() {
        try (QuantumCircuit circuit = new QuantumCircuit(1, 1)) {
            circuit.measure(0, 0);
            NoiseModel noise = new NoiseModel().withReadout0As1(1);

            SimulationResult result =
                Simulator.simulate(circuit, new SimulationOptions().withShots(100).withNoise(noise));

            assertEquals(Map.of("1", 100L), result.getCounts());
        }
    }

    @Test
    void what_a_simulation_refuses_is_an_exception_that_says_why() {
        SimulationOptions options = new SimulationOptions();

        assertRefused(options.withShots(0), ErrorKind.INVALID_INPUT, "needs 1 shot or more");
        assertRefused(
            options.withNoise(new NoiseModel().withBitFlip(2)),
            ErrorKind.INVALID_INPUT,
            "from 0 to 1, and not 2");
        assertRefused(options.withMaxQubits(1), ErrorKind.UNSUPPORTED, "qubits");
    }

    @Test
    void another_thread_can_use_a_circuit_while_it_is_simulated() throws InterruptedException {
        try (QuantumCircuit circuit = Circuits.newBellPair()) {
            Threads.assertUsableDuring(
                () -> Simulator.simulate(circuit, LONG_RUN), () -> assertEquals(4, circuit.size()));
        }
    }

    @Test
    void a_state_gives_its_amplitudes_and_probabilities() {
        try (QuantumCircuit circuit = new QuantumCircuit(2)) {
            circuit.x(0);
            Complex zero = new Complex(0, 0);
            Complex one = new Complex(1, 0);

            try (Statevector state = Simulator.getStatevector(circuit)) {
                assertEquals(2, state.numQubits());
                assertEquals(List.of(zero, one, zero, zero), state.amplitudes());
                assertEquals(one, state.amplitude(1));
                assertArrayEquals(new double[] {0, 1, 0, 0}, state.probabilities());
                assertEquals(Map.of("01", 1.0), state.probabilitiesDict());
                AlqontrolException refusal =
                    assertThrows(AlqontrolException.class, () -> state.amplitude(4));
                assertContains("there is no amplitude 4: the state has 4", refusal.getMessage());
            }
        }
    }

    @Test
    void a_state_goes_on_from_a_label_and_is_measured() {
        try (QuantumCircuit circuit = new QuantumCircuit(2);
            Statevector label = Statevector.fromLabel("+0")) {
            circuit.cx(1, 0);

            try (Statevector bell = label.evolve(circuit)) {
                Map<String, Long> counts = bell.sampleCounts(1000, 7);
                Statevector.Measurement measured = bell.measure(List.of(1), 3);

                assertEquals(List.of("00", "11"), List.copyOf(counts.keySet()));
                assertEquals(1000, counts.get("00") + counts.get("11"));
                assertEquals(counts, bell.sampleCounts(1000, 7));
                try (Statevector after = measured.state()) {
                    String both = measured.value().repeat(2);
                    assertEquals(List.of(both), List.copyOf(after.probabilitiesDict().keySet()));
                    Statevector.Measurement again = after.measure();
                    again.state().close();
                    assertEquals(both, again.value());
                }
                assertEquals(2, bell.probabilitiesDict().size());
            }
        }
        AlqontrolException refusal = assertThrows(AlqontrolException.class, () -> Statevector.fromLabel("0x"));
        assertContains("'0x' has 'x'", refusal.getMessage());
    }

    @Test
    void a_state_of_no_qubits_has_one_value() {
        try (QuantumCircuit circuit = new QuantumCircuit(); Statevector state = Simulator.getStatevector(circuit)) {
            assertEquals(Map.of("0", 1.0), state.probabilitiesDict());
        }
    }

    @Test
    void a_state_of_many_qubits_gives_what_fits_in_memory_and_refuses_the_rest() {
        try (QuantumCircuit circuit = new QuantumCircuit(21)) {
            circuit.x(20);

            try (Statevector state = Simulator.getStatevector(circuit)) {
                double[] probabilities = state.probabilities();
                assertEquals(1 << 21, probabilities.length);
                assertEquals(1, probabilities[1 << 20]);
                assertEquals(new Complex(1, 0), state.amplitude(1 << 20));
                for (Executable refused : List.<Executable>of(state::amplitudes, state::probabilitiesDict)) {
                    AlqontrolException refusal = assertThrows(AlqontrolException.class, refused);
                    assertEquals(ErrorKind.UNSUPPORTED, refusal.getKind());
                    assertContains(
                        "for 20 qubits at most, and the state has 21: use probabilities()",
                        refusal.getMessage());
                }
            }
        }
    }

    @Test
    void a_state_that_is_closed_is_refused() {
        try (QuantumCircuit circuit = new QuantumCircuit(1)) {
            Statevector state = Simulator.getStatevector(circuit);
            state.close();
            state.close();

            assertThrows(IllegalStateException.class, state::probabilities);
        }
    }

    @Test
    void an_observable_is_asked_of_a_state_and_of_counts() {
        List<PauliTerm> terms = List.of(new PauliTerm("ZZ", 1), new PauliTerm("XX", 0.5));
        Map<String, Long> measured = Map.of("00", 60L, "01", 10L, "11", 30L);
        try (QuantumCircuit circuit = new QuantumCircuit(2);
            SparsePauliOp observable = SparsePauliOp.fromList(terms);
            SparsePauliOp parity = SparsePauliOp.fromList(List.of(new PauliTerm("ZZ", 1)))) {
            circuit.h(0);
            circuit.cx(0, 1);

            try (Statevector state = Simulator.getStatevector(circuit)) {
                assertEquals(1.5, state.expectationValue(observable), 1e-12);
            }
            assertEquals(2, observable.numQubits());
            assertEquals(terms, observable.toList());
            assertEquals(0.8, Counts.getExpectationValue(measured, parity), 1e-12);
        }
    }

    @Test
    void a_circuit_of_500_qubits_has_an_expectation_value_though_no_state() {
        List<PauliTerm> terms = List.of(new PauliTerm("X".repeat(500), 2));
        try (QuantumCircuit circuit = new QuantumCircuit(500); SparsePauliOp parity = SparsePauliOp.fromList(terms)) {
            circuit.h(0);
            for (int qubit = 0; qubit < 499; qubit++) {
                circuit.cx(qubit, qubit + 1);
            }

            assertEquals(2, Simulator.getExpectationValue(circuit, parity));

            // A state of 500 qubits fits in no memory, and a t needs one.
            circuit.t(0);
            AlqontrolException refusal =
                assertThrows(AlqontrolException.class, () -> Simulator.getExpectationValue(circuit, parity));
            assertEquals(ErrorKind.UNSUPPORTED, refusal.getKind());
        }
    }

    @Test
    void some_gates_and_qubits_have_noise_of_their_own() {
        LocalNoise flip = new LocalNoise("x", List.of(0), new NoiseModel().withBitFlip(1));
        LocalNoise pair = new LocalNoise(List.of(1, 0), new NoiseModel().withDepolarizingPair(1));
        SimulationOptions options = new SimulationOptions().withShots(100);
        try (QuantumCircuit circuit = new QuantumCircuit(2)) {
            circuit.x(0);
            circuit.x(1);
            circuit.cx(0, 1);
            circuit.measureAll();

            NoiseModel flips = new NoiseModel().withLocal(List.of(flip));
            NoiseModel both = new NoiseModel().withLocal(List.of(flip, pair));

            assertEquals(Map.of("10", 100L), Simulator.simulate(circuit, options.withNoise(flips)).getCounts());
            assertEquals(4, Simulator.simulate(circuit, options.withNoise(both)).getCounts().size());
        }
    }

    @Test
    void an_observable_is_estimated_on_noisy_qubits() {
        SimulationOptions options =
            new SimulationOptions().withShots(10).withNoise(new NoiseModel().withPhaseFlip(1));
        try (QuantumCircuit circuit = new QuantumCircuit(1);
            SparsePauliOp observable = SparsePauliOp.fromList(List.of(new PauliTerm("X", 1)))) {
            circuit.h(0);

            assertEquals(-1, Simulator.estimateExpectationValue(circuit, observable, options), 1e-12);
        }
    }

    @Test
    void another_thread_can_use_what_an_expectation_value_is_worked_out_of() throws InterruptedException {
        List<PauliTerm> terms = List.of(new PauliTerm("Z".repeat(20), 1));
        try (QuantumCircuit circuit = Circuits.newLayers(20, 20);
            SparsePauliOp observable = SparsePauliOp.fromList(terms)) {
            Threads.assertUsableDuring(() -> Simulator.getExpectationValue(circuit, observable), () -> {
                assertEquals(20, circuit.numQubits());
                assertEquals(20, observable.numQubits());
            });
        }
    }

    private static void assertRefused(SimulationOptions options, ErrorKind kind, String message) {
        try (QuantumCircuit circuit = Circuits.newBellPair()) {
            // A circuit of Clifford gates alone may have any number of qubits.
            circuit.t(0);
            AlqontrolException refusal =
                assertThrows(AlqontrolException.class, () -> Simulator.simulate(circuit, options));
            assertEquals(kind, refusal.getKind());
            assertContains(message, refusal.getMessage());
        }
    }

    private static void assertContains(String expected, String text) {
        assertTrue(text.contains(expected), () -> "'" + expected + "' is not in: " + text);
    }
}
