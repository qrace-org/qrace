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
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import alqontrol.AlqontrolException;
import alqontrol.Coupling;
import alqontrol.FittedCircuit;
import alqontrol.QuantumCircuit;
import alqontrol.Simulator;
import alqontrol.Statevector;
import alqontrol.Target;
import alqontrol.TranspileOptions;
import alqontrol.Transpiler;
import alqontrol.tests.utils.Circuits;
import java.util.List;
import java.util.stream.IntStream;
import org.junit.jupiter.api.Test;

/** Circuits fitted to a device. */
class TranspileTests {
    private static final List<String> BASIS_GATES = List.of("rx", "ry", "rz", "cz");

    @Test
    void a_fitted_circuit_has_the_gates_of_the_target_only_on_qubits_it_couples() {
        TranspileOptions options = new TranspileOptions().withShouldResetQubits(false);
        try (QuantumCircuit circuit = new QuantumCircuit(3); Target target = newRow(3)) {
            circuit.h(0);
            circuit.cx(0, 1);
            circuit.cx(0, 2);

            try (FittedCircuit fitted = Transpiler.transpile(circuit, target, options);
                Statevector state = Simulator.getStatevector(fitted.circuit())) {
                assertTrue(BASIS_GATES.containsAll(fitted.circuit().countOps().keySet()));
                String program = fitted.circuit().toQasm();
                assertFalse(program.contains("cz $0, $2") || program.contains("cz $2, $0"), program);
                assertEquals(0.5, state.probabilities()[0], 1e-9);
                assertEquals(0.5, state.probabilities()[7], 1e-9);
            }
        }
    }

    @Test
    void a_target_gives_its_qubits_and_couplings() {
        try (Target target = newRow(3)) {
            assertEquals(List.of(0, 1, 2), target.qubits());
            assertEquals(List.of(new Coupling(0, 1), new Coupling(1, 2)), target.couplingMap());
        }
    }

    @Test
    void what_is_closed_is_refused() {
        try (QuantumCircuit circuit = Circuits.newBellPair()) {
            Target target = newRow(2);
            FittedCircuit fitted = Transpiler.transpile(circuit, target);
            fitted.close();
            target.close();

            assertThrows(IllegalStateException.class, () -> fitted.circuit().size());
            assertThrows(IllegalStateException.class, target::qubits);
            assertThrows(IllegalStateException.class, () -> Transpiler.transpile(circuit, target));
        }
    }

    @Test
    void what_the_library_refuses_of_a_device_is_an_exception() {
        TranspileOptions options = new TranspileOptions().withInitialLayout(List.of(0, 0));
        try (QuantumCircuit circuit = Circuits.newBellPair(); Target target = newRow(2)) {
            assertThrows(AlqontrolException.class, () -> Target.fromDeviceConfig("{"));
            assertThrows(AlqontrolException.class, () -> Transpiler.transpile(circuit, target, options));
        }
    }

    /** A device of qubits in a row, each coupled to the next. */
    private static Target newRow(int numQubits) {
        List<Coupling> couplingMap = IntStream.range(1, numQubits)
            .mapToObj(qubit -> new Coupling(qubit - 1, qubit))
            .toList();
        return new Target(numQubits, couplingMap, BASIS_GATES);
    }
}
