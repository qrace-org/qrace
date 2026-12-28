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

import alqontrol.Algorithms;
import alqontrol.AlqontrolException;
import alqontrol.Complex;
import alqontrol.Entanglement;
import alqontrol.ErrorKind;
import alqontrol.PauliTerm;
import alqontrol.QuantumCircuit;
import alqontrol.Simulator;
import alqontrol.SparsePauliOp;
import alqontrol.Statevector;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.regex.MatchResult;
import java.util.regex.Pattern;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;

/** Ready-made circuits. */
class AlgorithmsTests {
    private static final Pattern TIE = Pattern.compile("cx .*;");

    @Test
    void the_fourier_transform_of_0_has_every_value_alike() {
        try (QuantumCircuit transform = Algorithms.qft(2)) {
            assertEquals(List.of("00: 0.25", "01: 0.25", "10: 0.25", "11: 0.25"), getProbabilities(transform));
        }
    }

    @Test
    void a_phase_is_estimated() {
        try (QuantumCircuit turn = new QuantumCircuit(1); QuantumCircuit start = new QuantumCircuit(4)) {
            turn.p(3.0 / 8 * 2 * Math.PI, 0);
            start.x(3);

            try (QuantumCircuit estimation = Algorithms.phaseEstimation(3, turn)) {
                assertEquals(List.of("1011: 1.00"), getProbabilities(start.compose(estimation)));
            }
        }
    }

    @Test
    void a_search_finds_the_value_that_is_marked_from_either_start() {
        try (QuantumCircuit start = new QuantumCircuit(2);
            QuantumCircuit oracle = Algorithms.groverOracle(List.of("10"))) {
            start.h(0);
            start.h(1);

            try (QuantumCircuit step = Algorithms.groverOperator(oracle);
                QuantumCircuit sameStep = Algorithms.groverOperator(oracle, start)) {
                assertEquals(1, Algorithms.optimalNumIterations(1, 2));
                assertEquals(List.of("10: 1.00"), getProbabilities(start.compose(step)));
                assertEquals(List.of("10: 1.00"), getProbabilities(start.compose(sameStep)));
            }
        }
    }

    @Test
    void an_ansatz_has_3_layers_and_reverse_linear_ties_unless_told_otherwise() {
        try (QuantumCircuit real = Algorithms.realAmplitudes(3);
            QuantumCircuit sameReal = Algorithms.realAmplitudes(3, Entanglement.REVERSE_LINEAR, 3);
            QuantumCircuit complex = Algorithms.efficientSu2(3);
            QuantumCircuit sameComplex = Algorithms.efficientSu2(3, Entanglement.REVERSE_LINEAR, 3)) {
            assertEquals(sameReal.toQasm(), real.toQasm());
            assertEquals(12, real.parameters().size());
            assertEquals(sameComplex.toQasm(), complex.toQasm());
            assertEquals(24, complex.parameters().size());
        }
    }

    @Test
    void an_entanglement_says_which_qubits_a_layer_ties() {
        assertTies(Entanglement.REVERSE_LINEAR, "cx q[2], q[3];", 3);
        assertTies(Entanglement.LINEAR, "cx q[0], q[1];", 3);
        assertTies(Entanglement.CIRCULAR, "cx q[3], q[0];", 4);
        assertTies(Entanglement.FULL, "cx q[0], q[1];", 6);
    }

    @Test
    void a_cost_becomes_an_ansatz_of_one_layer_unless_told_otherwise() {
        List<PauliTerm> terms = List.of(new PauliTerm("IZZ", 1), new PauliTerm("ZZI", 1));
        try (SparsePauliOp cost = SparsePauliOp.fromList(terms);
            QuantumCircuit ansatz = Algorithms.qaoaAnsatz(cost);
            QuantumCircuit longer = Algorithms.qaoaAnsatz(cost, 2)) {
            assertEquals(List.of("beta_0", "gamma_0"), ansatz.parameters());
            assertEquals(List.of("beta_0", "beta_1", "gamma_0", "gamma_1"), longer.parameters());
        }
    }

    @Test
    void numbers_are_added_and_multiplied() {
        try (QuantumCircuit numbers = new QuantumCircuit(4)) {
            // a is 3, on qubits 0 and 1, and b is 2, on qubits 2 and 3.
            numbers.x(0);
            numbers.x(1);
            numbers.x(3);

            QuantumCircuit sum = new QuantumCircuit(6).compose(numbers).compose(Algorithms.adder(2));
            QuantumCircuit product = new QuantumCircuit(9).compose(numbers).compose(Algorithms.multiplier(2));

            assertEquals(List.of("010111: 1.00"), getProbabilities(sum));
            assertEquals(List.of("001101011: 1.00"), getProbabilities(product));
        }
    }

    @Test
    void a_state_is_prepared_and_one_that_a_circuit_left_is_prepared_again() {
        try (QuantumCircuit preparation =
                Algorithms.prepareState(List.of(new Complex(0.6, 0), new Complex(0, 0.8)));
            Statevector state = Simulator.getStatevector(preparation);
            QuantumCircuit samePreparation = Algorithms.prepareState(state.amplitudes());
            Statevector sameState = Simulator.getStatevector(samePreparation)) {
            List<Complex> amplitudes = sameState.amplitudes();

            assertEquals(2, amplitudes.size());
            assertEquals(0.6, amplitudes.get(0).real(), 1e-9);
            assertEquals(0, amplitudes.get(0).imaginary(), 1e-9);
            assertEquals(0, amplitudes.get(1).real(), 1e-9);
            assertEquals(0.8, amplitudes.get(1).imaginary(), 1e-9);
        }
    }

    @Test
    void what_cannot_be_part_of_a_ready_made_circuit_is_refused() {
        List<Complex> tooLong = List.of(new Complex(1, 0), new Complex(1, 0));
        try (QuantumCircuit measured = new QuantumCircuit(1)) {
            measured.measureAll();

            assertRefused(ErrorKind.INVALID_INPUT, () -> Algorithms.phaseEstimation(1, measured));
            assertRefused(ErrorKind.INVALID_INPUT, () -> Algorithms.groverOracle(List.of("0", "00")));
            assertRefused(ErrorKind.INVALID_INPUT, () -> Algorithms.prepareState(tooLong));
            assertRefused(ErrorKind.UNSUPPORTED, () -> Algorithms.adder(10_001));
        }
    }

    private static void assertTies(Entanglement entanglement, String firstTie, int tieCount) {
        try (QuantumCircuit ansatz = Algorithms.realAmplitudes(4, entanglement, 1)) {
            List<String> ties = TIE.matcher(ansatz.toQasm()).results().map(MatchResult::group).toList();
            assertEquals(firstTie, ties.get(0));
            assertEquals(tieCount, ties.size());
        }
    }

    private static void assertRefused(ErrorKind kind, Executable action) {
        assertEquals(kind, assertThrows(AlqontrolException.class, action).getKind());
    }

    /** The values the qubits of a circuit may have, each as a key of counts, and how likely it is. */
    private static List<String> getProbabilities(QuantumCircuit circuit) {
        List<String> probabilities = new ArrayList<>();
        try (Statevector state = Simulator.getStatevector(circuit)) {
            state.probabilitiesDict().forEach((bits, probability) -> {
                if (probability > 1e-9) {
                    probabilities.add(String.format(Locale.ROOT, "%s: %.2f", bits, probability));
                }
            });
        }
        return probabilities;
    }
}
