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

import alqontrol.Algorithms;
import alqontrol.AlqontrolException;
import alqontrol.Counts;
import alqontrol.Coupling;
import alqontrol.DrawOptions;
import alqontrol.Entanglement;
import alqontrol.LatexOptions;
import alqontrol.PauliTerm;
import alqontrol.Qasm;
import alqontrol.QuantumCircuit;
import alqontrol.SimulationOptions;
import alqontrol.Simulator;
import alqontrol.SparsePauliOp;
import alqontrol.Statevector;
import alqontrol.Target;
import alqontrol.TranspileOptions;
import alqontrol.Transpiler;
import alqontrol.tests.utils.Circuits;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;

/** Mistakes of the calling program, which Java's own exceptions name the argument of. */
class ArgumentTests {
    private static final List<Integer> NO_QUBITS = null;

    @Test
    void a_number_below_0_is_refused_by_name() {
        try (QuantumCircuit circuit = new QuantumCircuit(2, 2);
            QuantumCircuit empty = new QuantumCircuit(1);
            Statevector state = Simulator.getStatevector(empty)) {
            assertRefused("numQubits", () -> new QuantumCircuit(-1));
            assertRefused("numClbits", () -> new QuantumCircuit(1, -1));
            assertRefused("size", () -> circuit.addQuantumRegister(-1, "a"));
            assertRefused("size", () -> circuit.addClassicalRegister(-1, "a"));
            assertRefused("qubit", () -> circuit.measure(-1, 0));
            assertRefused("clbit", () -> circuit.measure(0, -1));
            assertRefused("qubit", () -> circuit.reset(-1));
            assertRefused("qubits", () -> circuit.barrier(0, -1));
            assertRefused("qubits", () -> circuit.delay(1, -1, "ns"));
            assertRefused("qubits", () -> circuit.compose(circuit, List.of(-1)));
            assertRefused("clbits", () -> circuit.compose(circuit, List.of(0, 1), List.of(-1)));
            assertRefused("numCtrlQubits", () -> circuit.control(-1));
            assertRefused("index", () -> state.amplitude(-1));
            assertRefused("couplingMap", () -> new Target(2, List.of(new Coupling(0, -1)), List.of()));
            assertRefused("numQubits", () -> new Target(-1, List.of(), List.of()));
            assertRefused("counts", () -> Counts.drawHistogramSvg(Map.of("0", -1L)));
            assertRefused("numQubits", () -> Algorithms.qft(-1));
            assertRefused("numEvaluationQubits", () -> Algorithms.phaseEstimation(-1, circuit));
            assertRefused("numSolutions", () -> Algorithms.optimalNumIterations(-1, 2));
            assertRefused("reps", () -> Algorithms.realAmplitudes(2, Entanglement.FULL, -1));
            assertRefused("numStateQubits", () -> Algorithms.adder(-1));
            assertRefused("numStateQubits", () -> Algorithms.multiplier(-1));
            assertEquals(0, circuit.size());
        }
    }

    @Test
    void a_qubit_below_0_is_refused_by_the_gate_it_is_for() {
        try (QuantumCircuit circuit = new QuantumCircuit(1)) {
            IllegalArgumentException refusal =
                assertThrows(IllegalArgumentException.class, () -> circuit.h(-1));

            assertEquals("qubits has -1 in it: a qubit of 'h' is a number from 0", refusal.getMessage());
        }
    }

    @Test
    void an_option_out_of_range_is_refused_by_name() {
        TranspileOptions options = new TranspileOptions();
        try (QuantumCircuit circuit = Circuits.newBellPair(); Target target = new Target(2, List.of(), List.of())) {
            assertRefused("shots", () -> Simulator.simulate(circuit, new SimulationOptions().withShots(-1)));
            assertRefused("maxQubits", () -> Simulator.simulate(circuit, new SimulationOptions().withMaxQubits(-1)));
            for (int level : new int[] {-1, 4, 256}) {
                assertRefused(
                    "optimizationLevel",
                    () -> Transpiler.transpile(circuit, target, options.withOptimizationLevel(level)));
            }
            assertRefused(
                "initialLayout",
                () -> Transpiler.transpile(circuit, target, options.withInitialLayout(List.of(0, -1))));
            assertThrows(AlqontrolException.class, () -> circuit.draw(new DrawOptions().withFold(-2)));
            assertThrows(AlqontrolException.class, () -> circuit.drawLatex(new LatexOptions().withFold(-2)));
        }
    }

    @Test
    void null_is_refused_by_name() {
        try (QuantumCircuit circuit = new QuantumCircuit(1);
            Target target = new Target(1, List.of(), List.of());
            SparsePauliOp observable = SparsePauliOp.fromList(List.of(new PauliTerm("Z", 1)));
            Statevector state = Simulator.getStatevector(circuit)) {
            assertNull("qasm", () -> QuantumCircuit.fromQasm(null));
            assertNull("path", () -> QuantumCircuit.fromQasmFile((Path) null));
            assertNull("qasm", () -> Qasm.format(null));
            assertNull("qasm", () -> Qasm.convertQasm2(null));
            assertNull("name", () -> circuit.addQuantumRegister(1, null));
            assertNull("name", () -> circuit.append(null, List.of(), List.of(0)));
            assertNull("angles", () -> circuit.append("h", null, List.of(0)));
            assertNull("qubits", () -> circuit.append("h", List.of(), null));
            assertNull("qubits", () -> circuit.append("h", List.of(), Arrays.asList(0, null)));
            assertNull("clbits", () -> circuit.measure(List.of(0), null));
            assertNull("qubits", () -> circuit.barrier(NO_QUBITS));
            assertNull("unit", () -> circuit.delay(1, 0, null));
            assertNull("values", () -> circuit.assignParameters(null));
            assertNull("values", () -> circuit.assignParameters(Collections.singletonMap("theta", null)));
            assertNull("other", () -> circuit.compose(null));
            assertNull("options", () -> circuit.draw(null));
            assertNull("options", () -> circuit.drawLatex(null));
            assertNull("circuit", () -> Simulator.simulate(null));
            assertNull("options", () -> Simulator.simulate(circuit, null));
            assertNull("circuit", () -> Simulator.getStatevector(null));
            assertNull("circuit", () -> Simulator.getExpectationValue(null, observable));
            assertNull("observable", () -> Simulator.getExpectationValue(circuit, null));
            assertNull("circuit", () -> Simulator.getGradient(null, Map.of(), observable));
            assertNull("values", () -> Simulator.getGradient(circuit, null, observable));
            assertNull("observable", () -> Simulator.getGradient(circuit, Map.of(), null));
            assertNull("observable", () -> state.expectationValue(null));
            assertNull("observable", () -> Counts.getExpectationValue(Map.of(), null));
            assertNull("counts", () -> Counts.getExpectationValue(null, observable));
            assertNull("counts", () -> Counts.drawHistogramSvg(null));
            assertNull("counts", () -> Counts.drawHistogramSvg(Collections.singletonMap("0", null)));
            assertNull("list", () -> SparsePauliOp.fromList(null));
            assertNull("circuit", () -> Transpiler.transpile(null, target));
            assertNull("target", () -> Transpiler.transpile(circuit, null));
            assertNull(
                "initialLayout",
                () -> new TranspileOptions().withInitialLayout(Collections.singletonList(null)));
            assertNull("couplingMap", () -> new Target(1, null, List.of()));
            assertNull("basisGates", () -> new Target(1, List.of(), null));
            assertNull("basisGates", () -> new Target(1, List.of(), Collections.singletonList(null)));
            assertNull("text", () -> Target.fromDeviceConfig(null));
            assertNull("unitary", () -> Algorithms.phaseEstimation(1, null));
            assertNull("markedStates", () -> Algorithms.groverOracle(null));
            assertNull("markedStates", () -> Algorithms.groverOracle(Collections.singletonList(null)));
            assertNull("oracle", () -> Algorithms.groverOperator(null));
            assertNull("statePreparation", () -> Algorithms.groverOperator(circuit, null));
            assertNull("entanglement", () -> Algorithms.efficientSu2(1, null, 1));
            assertNull("costOperator", () -> Algorithms.qaoaAnsatz(null));
            assertNull("amplitudes", () -> Algorithms.prepareState(null));
            assertNull("amplitudes", () -> Algorithms.prepareState(Collections.singletonList(null)));
            assertNull("circuit", () -> Counts.fromShots(null, Map.of()));
            assertNull("measured", () -> Counts.fromShots(circuit, null));
            assertNull("measured", () -> Counts.fromShots(circuit, Collections.singletonMap("c[0]", null)));
        }
    }

    @Test
    void a_text_with_a_zero_character_is_refused_by_name() {
        assertRefused("qasm", () -> Qasm.format("qubit q;\0 h q;"));
    }

    private static void assertRefused(String name, Executable action) {
        String message = assertThrows(IllegalArgumentException.class, action).getMessage();
        assertTrue(message.startsWith(name + " "), message);
    }

    private static void assertNull(String name, Executable action) {
        assertEquals(name, assertThrows(NullPointerException.class, action).getMessage());
    }
}
