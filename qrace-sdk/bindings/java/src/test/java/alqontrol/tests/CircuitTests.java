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
import alqontrol.Condition;
import alqontrol.ErrorKind;
import alqontrol.Instruction;
import alqontrol.QuantumCircuit;
import alqontrol.Register;
import alqontrol.Simulator;
import alqontrol.tests.utils.Circuits;
import alqontrol.tests.utils.Repository;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;

/** Circuits: how they are made, read, changed and combined. */
class CircuitTests {
    private static final String PARAMETRIC_PROGRAM =
        "input float theta; input float phi; qubit q; rx(theta) q; rz(phi) q;";

    @Test
    void a_circuit_is_made_with_as_many_qubits_and_bits_as_it_is_given() {
        try (QuantumCircuit circuit = new QuantumCircuit(3, 2)) {
            assertEquals(3, circuit.numQubits());
            assertEquals(2, circuit.numClbits());
            assertEquals(List.of(new Register("q", 3)), circuit.qregs());
            assertEquals(List.of(new Register("c", 2)), circuit.cregs());
        }
    }

    @Test
    void registers_are_added_to_a_circuit_of_none() {
        try (QuantumCircuit circuit = new QuantumCircuit()) {
            circuit.addQuantumRegister(2, "data");
            circuit.addQuantumRegister(1, "ancilla");
            circuit.addClassicalRegister(1, "flag");

            assertEquals(List.of(new Register("data", 2), new Register("ancilla", 1)), circuit.qregs());
            assertEquals(List.of(new Register("flag", 1)), circuit.cregs());
        }
    }

    @Test
    void a_circuit_is_read_from_a_file() {
        try (QuantumCircuit circuit = QuantumCircuit.fromQasmFile(Repository.getPath("examples/bell.qasm"));
            QuantumCircuit expected = Circuits.newBellPair()) {
            assertEquals(expected.countOps(), circuit.countOps());
        }
    }

    @Test
    void a_mistake_in_a_program_is_thrown_with_its_line_and_column() {
        AlqontrolException refusal =
            assertThrows(AlqontrolException.class, () -> QuantumCircuit.fromQasm("qubit q;\n\n  ¤"));

        assertEquals(ErrorKind.INVALID_INPUT, refusal.getKind());
        assertEquals(3, refusal.getLine());
        assertEquals(3, refusal.getColumn());
        assertContains("unexpected character '¤'", refusal.getMessage());
    }

    @Test
    void a_gate_on_a_qubit_the_circuit_lacks_is_refused_and_leaves_it_as_it_was() {
        try (QuantumCircuit circuit = new QuantumCircuit(2)) {
            AlqontrolException refusal = assertThrows(AlqontrolException.class, () -> circuit.h(2));

            assertContains("there is no qubit 2: the circuit has 2", refusal.getMessage());
            assertEquals(0, circuit.size());
        }
    }

    @Test
    void a_list_of_qubits_is_measured_into_a_list_of_as_many_bits() {
        try (QuantumCircuit circuit = new QuantumCircuit(2, 2)) {
            circuit.measure(List.of(0, 1), List.of(1, 0));

            assertContains("c[1] = measure q[0];\nc[0] = measure q[1];", circuit.toQasm());
            AlqontrolException refusal = assertThrows(
                AlqontrolException.class,
                () -> circuit.measure(List.of(0, 1), List.of(0)));
            assertContains("2 qubits cannot be measured into 1 bits", refusal.getMessage());
        }
    }

    @Test
    void a_barrier_is_on_the_qubits_it_is_given_or_on_all() {
        try (QuantumCircuit circuit = new QuantumCircuit(3)) {
            circuit.barrier(0, 2);
            circuit.barrier(List.of(1));
            circuit.barrier();

            assertContains("barrier q[0], q[2];\nbarrier q[1];\nbarrier;", circuit.toQasm());
        }
    }

    @Test
    void a_circuit_lists_what_it_does() {
        String program = "include \"stdgates.inc\"; qubit[2] q; bit[2] c; bit d; negctrl @ rx(0.5) q[1], q[0];"
            + " c = measure q; d = measure q[0];"
            + " if (c == 2) { x q[1]; if (d) { delay[2s] q[0]; } } else { h q[0]; }";
        try (QuantumCircuit circuit = QuantumCircuit.fromQasm(program)) {
            List<Instruction> instructions = circuit.instructions();

            assertEquals(5, instructions.size());
            assertEquals(
                new Instruction("crx_o0", List.of(0.5), List.of(1, 0), List.of(), null, List.of(), List.of()),
                instructions.get(0));
            assertEquals(
                new Instruction("measure", List.of(), List.of(1), List.of(1), null, List.of(), List.of()),
                instructions.get(2));
            Instruction branch = instructions.get(4);
            assertEquals(new Condition(List.of(0, 1), List.of(2)), branch.condition());
            assertEquals("x", branch.ifBlock().get(0).name());
            assertEquals("h", branch.elseBlock().get(0).name());
            Instruction inner = branch.ifBlock().get(1);
            assertEquals(new Condition(List.of(2), List.of(1)), inner.condition());
            assertEquals(List.of(2.0), inner.ifBlock().get(0).params());
        }
    }

    @Test
    void a_name_in_an_angle_is_a_new_parameter_of_the_circuit() {
        try (QuantumCircuit circuit = new QuantumCircuit(1)) {
            circuit.rx("2 * theta", 0);
            circuit.appendExpressions("U", List.of("theta", "0.5", "phi"), List.of(0));

            assertEquals(List.of("theta", "phi"), circuit.parameters());
            assertContains("rx(2 * theta) q[0];\nU(theta, 0.5, phi) q[0];", circuit.toQasm());
        }
    }

    @Test
    void a_parameter_is_given_a_value_in_a_new_circuit() {
        try (QuantumCircuit circuit = QuantumCircuit.fromQasm(PARAMETRIC_PROGRAM);
            QuantumCircuit assigned = circuit.assignParameters(Map.of("phi", 0.5))) {
            assertEquals(List.of("theta"), assigned.parameters());
            assertEquals(List.of("theta", "phi"), circuit.parameters());
            AlqontrolException refusal = assertThrows(
                AlqontrolException.class,
                () -> circuit.assignParameters(Map.of("lam", 1.0)));
            assertContains("no input named 'lam'", refusal.getMessage());
        }
    }

    @Test
    void a_copy_is_apart_from_its_circuit() {
        try (QuantumCircuit circuit = Circuits.newBellPair(); QuantumCircuit copy = circuit.copy()) {
            String program = circuit.toQasm();

            circuit.x(0);

            assertEquals(program, copy.toQasm());
        }
    }

    @Test
    void a_circuit_made_of_others_leaves_them_as_they_are() {
        try (QuantumCircuit circuit = new QuantumCircuit(3); QuantumCircuit flip = new QuantumCircuit(1)) {
            circuit.h(0);
            flip.x(0);

            try (QuantumCircuit controlled = flip.control();
                QuantumCircuit withControlled = circuit.compose(controlled, List.of(2, 0));
                QuantumCircuit composed = withControlled.compose(flip, List.of(1));
                QuantumCircuit doubled = circuit.compose(circuit)) {
                assertContains("h q[0];\ncx q[2], q[0];\nx q[1];", composed.toQasm());
                assertEquals(2, doubled.size());
            }
            assertEquals(1, circuit.size());
            assertEquals(1, flip.numQubits());
        }
    }

    @Test
    void a_power_takes_the_least_number_there_is() {
        try (QuantumCircuit empty = new QuantumCircuit(1); QuantumCircuit power = empty.power(Integer.MIN_VALUE)) {
            assertEquals(0, power.size());
        }
    }

    @Test
    void what_a_circuit_gives_cannot_be_changed() {
        try (QuantumCircuit circuit = Circuits.newBellPair()) {
            assertThrows(UnsupportedOperationException.class, () -> circuit.qregs().clear());
            assertThrows(UnsupportedOperationException.class, () -> circuit.countOps().clear());
        }
    }

    @Test
    void a_circuit_that_is_closed_is_refused() {
        QuantumCircuit circuit = new QuantumCircuit(1);
        circuit.close();
        circuit.close();

        assertThrows(IllegalStateException.class, () -> circuit.h(0));
        assertThrows(IllegalStateException.class, () -> circuit.measure(List.of(), List.of()));
        IllegalStateException refusal =
            assertThrows(IllegalStateException.class, () -> Simulator.simulate(circuit));
        assertEquals("the circuit is closed", refusal.getMessage());
    }

    private static void assertContains(String expected, String text) {
        assertTrue(text.contains(expected), () -> "'" + expected + "' is not in: " + text);
    }
}
