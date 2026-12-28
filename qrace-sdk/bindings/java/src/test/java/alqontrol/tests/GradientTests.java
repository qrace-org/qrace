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
import alqontrol.Entanglement;
import alqontrol.ErrorKind;
import alqontrol.PauliTerm;
import alqontrol.QuantumCircuit;
import alqontrol.Simulator;
import alqontrol.SparsePauliOp;
import alqontrol.tests.utils.Threads;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;

/** How fast an expectation value grows with the parameters of a circuit. */
class GradientTests {
    /** Its state is expected to measure {@code cos(a) * cos(b)} of ZZ. */
    private static final String TWO_ANGLES =
        "input float a; input float b; qubit[2] q; rx(a) q[0]; ry(b) q[1];";

    private static final Map<String, Double> SOME_ANGLES = Map.of("b", 0.3, "a", 0.7);

    @Test
    void a_gradient_has_a_number_a_parameter_in_the_order_of_the_circuit() {
        try (QuantumCircuit circuit = QuantumCircuit.fromQasm(TWO_ANGLES);
            SparsePauliOp energy = SparsePauliOp.fromList(List.of(new PauliTerm("ZZ", 2)))) {
            double[] gradient = Simulator.getGradient(circuit, SOME_ANGLES, energy);

            assertEquals(2, gradient.length);
            assertEquals(-2 * Math.sin(0.7) * Math.cos(0.3), gradient[0], 1e-8);
            assertEquals(-2 * Math.cos(0.7) * Math.sin(0.3), gradient[1], 1e-8);
        }
    }

    @Test
    void another_thread_can_use_what_a_gradient_is_worked_out_of() throws InterruptedException {
        List<PauliTerm> terms = List.of(new PauliTerm("Z".repeat(20), 1));
        try (QuantumCircuit ansatz = Algorithms.realAmplitudes(20, Entanglement.LINEAR, 10);
            SparsePauliOp observable = SparsePauliOp.fromList(terms)) {
            Map<String, Double> values = new HashMap<>();
            ansatz.parameters().forEach(name -> values.put(name, 0.1));

            Threads.assertUsableDuring(() -> Simulator.getGradient(ansatz, values, observable), () -> {
                assertEquals(20, ansatz.numQubits());
                assertEquals(20, observable.numQubits());
            });
        }
    }

    @Test
    void what_has_no_gradient_is_refused() {
        Map<String, Double> oneAngle = Map.of("a", 0.7);
        try (QuantumCircuit circuit = QuantumCircuit.fromQasm(TWO_ANGLES);
            QuantumCircuit measured =
                QuantumCircuit.fromQasm("input float a; qubit q; rx(a) q; measure q; h q;");
            SparsePauliOp energy = SparsePauliOp.fromList(List.of(new PauliTerm("ZZ", 2)));
            SparsePauliOp small = SparsePauliOp.fromList(List.of(new PauliTerm("Z", 1)))) {
            assertRefused(() -> Simulator.getGradient(circuit, oneAngle, energy));
            assertRefused(() -> Simulator.getGradient(circuit, SOME_ANGLES, small));
            assertRefused(() -> Simulator.getGradient(measured, oneAngle, small));
        }
    }

    private static void assertRefused(Executable action) {
        assertEquals(ErrorKind.INVALID_INPUT, assertThrows(AlqontrolException.class, action).getKind());
    }
}
