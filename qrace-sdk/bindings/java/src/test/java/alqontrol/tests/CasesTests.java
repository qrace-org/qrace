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

import alqontrol.Algorithms;
import alqontrol.AlqontrolException;
import alqontrol.Complex;
import alqontrol.Counts;
import alqontrol.Coupling;
import alqontrol.DrawOptions;
import alqontrol.Entanglement;
import alqontrol.FittedCircuit;
import alqontrol.HistogramOptions;
import alqontrol.LatexOptions;
import alqontrol.NoiseModel;
import alqontrol.PauliTerm;
import alqontrol.Qasm;
import alqontrol.QuantumCircuit;
import alqontrol.Register;
import alqontrol.Relaxation;
import alqontrol.SimulationOptions;
import alqontrol.SimulationResult;
import alqontrol.Simulator;
import alqontrol.SparsePauliOp;
import alqontrol.Statevector;
import alqontrol.SvgOptions;
import alqontrol.Target;
import alqontrol.Theme;
import alqontrol.TranspileOptions;
import alqontrol.Transpiler;
import alqontrol.tests.utils.Cases;
import alqontrol.tests.utils.Cases.Algorithm;
import alqontrol.tests.utils.Cases.Call;
import alqontrol.tests.utils.Cases.Case;
import alqontrol.tests.utils.Cases.Combination;
import alqontrol.tests.utils.Cases.Drawing;
import alqontrol.tests.utils.Cases.Fit;
import alqontrol.tests.utils.Cases.Noise;
import alqontrol.tests.utils.Cases.Run;
import alqontrol.tests.utils.Cases.Search;
import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.lang.reflect.InvocationTargetException;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.stream.Stream;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.TestFactory;

/** The cases every wrapper runs: each must give what Rust gives. */
class CasesTests {
    /** How far apart two numbers may be that are the same, as their last digits differ between processors. */
    private static final double TOLERANCE = 1e-9;

    @TestFactory
    Stream<DynamicTest> a_case_gives_what_it_does_in_rust() {
        Map<String, JsonNode> expected = Cases.readExpected();
        return Cases.readCases().stream().map(testCase -> DynamicTest.dynamicTest(testCase.name(), () -> {
            JsonNode outcome = Cases.toJson(getOutcomeOrError(testCase));

            assertSame(expected.get(testCase.name()), outcome, testCase.name());
        }));
    }

    /** Checks that two values are the same, but for the last digits of their numbers. */
    private static void assertSame(JsonNode expected, JsonNode actual, String place) {
        assertEquals(expected.getNodeType(), actual.getNodeType(), place);
        if (expected.isObject()) {
            assertEquals(getNames(expected), getNames(actual), place);
            expected.fieldNames().forEachRemaining(
                name -> assertSame(expected.get(name), actual.get(name), place + ", " + name));
        } else if (expected.isArray()) {
            assertEquals(expected.size(), actual.size(), place);
            for (int index = 0; index < expected.size(); index++) {
                assertSame(expected.get(index), actual.get(index), place + ", " + index);
            }
        } else if (expected.isNumber()) {
            assertEquals(expected.doubleValue(), actual.doubleValue(), TOLERANCE, place);
        } else {
            assertEquals(expected, actual, place);
        }
    }

    private static List<String> getNames(JsonNode value) {
        List<String> names = new ArrayList<>();
        value.fieldNames().forEachRemaining(names::add);
        return names.stream().sorted().toList();
    }

    private static Map<String, Object> getOutcomeOrError(Case testCase) {
        try {
            return getOutcome(testCase);
        } catch (AlqontrolException error) {
            return Map.of("error", describeError(error));
        }
    }

    /** All that is known of a case, by name. */
    private static Map<String, Object> getOutcome(Case testCase) {
        Map<String, Object> outcome = new HashMap<>();
        if (testCase.counts() != null) {
            Map<String, Long> counts = new LinkedHashMap<>();
            testCase.counts().forEach(pair -> counts.put(pair.get(0).textValue(), pair.get(1).longValue()));
            addCounts(outcome, counts, testCase);
            return outcome;
        }
        addPrograms(outcome, testCase);
        if (testCase.search() != null) {
            Search search = testCase.search();
            outcome.put(
                "optimal_num_iterations",
                Algorithms.optimalNumIterations(search.numSolutions(), search.numQubits()));
        }
        try (QuantumCircuit unassigned = getCircuit(testCase)) {
            if (!testCase.callsOnCopy().isEmpty()) {
                outcome.put("qasm_of_copy", changeCopy(unassigned, testCase.callsOnCopy()));
            }
            if (!testCase.combinations().isEmpty()) {
                outcome.put("combinations", combine(unassigned, testCase.combinations()));
            }
            addCircuit(outcome, unassigned);
            if (testCase.hasGradient()) {
                try (SparsePauliOp observable = getObservable(testCase.observable())) {
                    outcome.put("gradient", Simulator.getGradient(unassigned, testCase.values(), observable));
                }
            }
            try (QuantumCircuit circuit = unassigned.assignParameters(testCase.values())) {
                addWhatACircuitGives(outcome, circuit, testCase);
            }
        }
        return outcome;
    }

    private static void addWhatACircuitGives(Map<String, Object> outcome, QuantumCircuit circuit, Case testCase) {
        outcome.put("text", circuit.draw());
        outcome.put("svg", circuit.drawSvg());
        outcome.put("latex", circuit.drawLatex());
        outcome.put("drawings", testCase.drawings().stream().map(drawing -> draw(circuit, drawing)).toList());
        addSize(outcome, circuit);
        if (testCase.run() != null) {
            addRun(outcome, circuit, testCase.run(), testCase);
        }
        if (testCase.hasState()) {
            addState(outcome, circuit, testCase);
        }
        if (testCase.hasExpectationValue()) {
            try (SparsePauliOp observable = getObservable(testCase.observable())) {
                outcome.put("expectation_value", Simulator.getExpectationValue(circuit, observable));
            }
        }
        if (testCase.measured() != null) {
            outcome.put("counts_of_shots", toPairs(Counts.fromShots(circuit, testCase.measured())));
        }
        if (testCase.fit() != null) {
            outcome.put("fitted", fitCircuit(circuit, testCase.fit(), testCase));
        }
    }

    /** The program of the case, formatted and as OpenQASM 3, if it is asked for so. */
    private static void addPrograms(Map<String, Object> outcome, Case testCase) {
        if (testCase.isFormatted()) {
            outcome.put("formatted", Qasm.format(testCase.qasm()));
        }
        if (testCase.isConverted()) {
            outcome.put("converted", Qasm.convertQasm2(testCase.qasm()));
        }
    }

    private static QuantumCircuit getCircuit(Case testCase) {
        QuantumCircuit circuit = startCircuit(testCase);
        testCase.calls().forEach(call -> makeCall(circuit, call));
        return circuit;
    }

    private static QuantumCircuit startCircuit(Case testCase) {
        if (testCase.qasm() != null) {
            return QuantumCircuit.fromQasm(testCase.qasm());
        }
        if (testCase.qasmFile() != null) {
            return QuantumCircuit.fromQasmFile(Cases.getPath(testCase.qasmFile()));
        }
        if (testCase.algorithm() != null) {
            return makeAlgorithm(testCase.algorithm());
        }
        return new QuantumCircuit(testCase.circuit().qubits(), testCase.circuit().clbits());
    }

    private static QuantumCircuit makeAlgorithm(Algorithm algorithm) {
        int numQubits = algorithm.numQubits();
        return switch (algorithm.name()) {
            case "qft" -> Algorithms.qft(numQubits);
            case "phase_estimation" ->
                Algorithms.phaseEstimation(numQubits, QuantumCircuit.fromQasm(algorithm.unitary()));
            case "grover_oracle" -> Algorithms.groverOracle(algorithm.markedStates());
            case "grover_operator" -> makeGroverOperator(algorithm);
            case "real_amplitudes" -> algorithm.reps() == null
                ? Algorithms.realAmplitudes(numQubits)
                : Algorithms.realAmplitudes(numQubits, getEntanglement(algorithm), algorithm.reps());
            case "efficient_su2" -> algorithm.reps() == null
                ? Algorithms.efficientSu2(numQubits)
                : Algorithms.efficientSu2(numQubits, getEntanglement(algorithm), algorithm.reps());
            case "qaoa_ansatz" -> algorithm.reps() == null
                ? Algorithms.qaoaAnsatz(getObservable(algorithm.costOperator()))
                : Algorithms.qaoaAnsatz(getObservable(algorithm.costOperator()), algorithm.reps());
            case "adder" -> Algorithms.adder(numQubits);
            case "multiplier" -> Algorithms.multiplier(numQubits);
            case "prepare_state" -> Algorithms.prepareState(algorithm.amplitudes().stream()
                .map(amplitude -> new Complex(amplitude.get(0), amplitude.get(1)))
                .toList());
            default -> throw new IllegalArgumentException("there is no circuit " + algorithm);
        };
    }

    private static QuantumCircuit makeGroverOperator(Algorithm algorithm) {
        QuantumCircuit oracle = QuantumCircuit.fromQasm(algorithm.oracle());
        if (algorithm.statePreparation() == null) {
            return Algorithms.groverOperator(oracle);
        }
        return Algorithms.groverOperator(oracle, QuantumCircuit.fromQasm(algorithm.statePreparation()));
    }

    private static Entanglement getEntanglement(Algorithm algorithm) {
        return Entanglement.valueOf(algorithm.entanglement().toUpperCase(Locale.ROOT));
    }

    private static void makeCall(QuantumCircuit circuit, Call call) {
        switch (call.method()) {
            case "add_quantum_register" -> circuit.addQuantumRegister(call.size(), call.name());
            case "add_classical_register" -> circuit.addClassicalRegister(call.size(), call.name());
            case "append" -> circuit.append(call.name(), call.params(), call.qubits());
            case "barrier" -> circuit.barrier(call.qubits());
            case "delay" -> circuit.delay(call.params().get(0), call.qubits(), call.unit());
            case "measure" -> circuit.measure(call.qubits(), call.clbits());
            case "measure_all" -> circuit.measureAll();
            default -> callByName(circuit, call);
        }
    }

    /** Calls a gate or {@code reset}: a method named as Qiskit's is, of angles and then qubits. */
    private static void callByName(QuantumCircuit circuit, Call call) {
        List<Class<?>> types = new ArrayList<>();
        call.params().forEach(angle -> types.add(double.class));
        call.qubits().forEach(qubit -> types.add(int.class));
        Object[] arguments = Stream.concat(call.params().stream(), call.qubits().stream()).toArray();
        try {
            QuantumCircuit.class.getMethod(call.method(), types.toArray(Class<?>[]::new)).invoke(circuit, arguments);
        } catch (InvocationTargetException error) {
            throw (RuntimeException) error.getCause();
        } catch (ReflectiveOperationException error) {
            throw new IllegalArgumentException("a circuit has no method " + call, error);
        }
    }

    private static String changeCopy(QuantumCircuit circuit, List<Call> calls) {
        try (QuantumCircuit copy = circuit.copy()) {
            calls.forEach(call -> makeCall(copy, call));
            return copy.toQasm();
        }
    }

    /** The programs of the circuits that are made of one. */
    private static List<String> combine(QuantumCircuit circuit, List<Combination> combinations) {
        List<String> programs = new ArrayList<>();
        for (Combination combination : combinations) {
            try (QuantumCircuit combined = combine(circuit, combination)) {
                programs.add(combined.toQasm());
            }
        }
        return programs;
    }

    private static QuantumCircuit combine(QuantumCircuit circuit, Combination combination) {
        return switch (combination.method()) {
            case "compose" -> {
                try (QuantumCircuit other = QuantumCircuit.fromQasm(combination.qasm())) {
                    yield circuit.compose(other, combination.qubits(), combination.clbits());
                }
            }
            case "inverse" -> circuit.inverse();
            case "control" -> circuit.control(combination.numCtrlQubits());
            case "power" -> circuit.power(combination.exponent());
            default -> throw new IllegalArgumentException("a circuit has no method " + combination);
        };
    }

    private static void addCircuit(Map<String, Object> outcome, QuantumCircuit circuit) {
        outcome.put("qasm", circuit.toQasm());
        outcome.put("num_qubits", circuit.numQubits());
        outcome.put("num_clbits", circuit.numClbits());
        outcome.put("qregs", toPairs(circuit.qregs()));
        outcome.put("cregs", toPairs(circuit.cregs()));
        outcome.put("parameters", circuit.parameters());
    }

    private static List<List<Object>> toPairs(List<Register> registers) {
        return registers.stream().map(register -> List.<Object>of(register.name(), register.size())).toList();
    }

    private static List<List<Object>> toPairs(Map<String, ?> values) {
        return values.entrySet().stream().map(entry -> List.<Object>of(entry.getKey(), entry.getValue())).toList();
    }

    private static String draw(QuantumCircuit circuit, Drawing drawing) {
        return switch (drawing.output()) {
            case "text" -> circuit.draw(new DrawOptions(drawing.fold()));
            case "svg" -> circuit.drawSvg(new SvgOptions(drawing.fold(), drawing.scale(), getTheme(drawing)));
            case "latex" -> circuit.drawLatex(new LatexOptions(drawing.fold()));
            default -> throw new IllegalArgumentException("there is no drawing " + drawing);
        };
    }

    private static Theme getTheme(Drawing drawing) {
        return drawing.theme() == null ? null : Theme.valueOf(drawing.theme().toUpperCase(Locale.ROOT));
    }

    private static void addSize(Map<String, Object> outcome, QuantumCircuit circuit) {
        outcome.put("depth", circuit.depth());
        outcome.put("size", circuit.size());
        outcome.put("count_ops", toPairs(circuit.countOps()));
    }

    private static void addRun(Map<String, Object> outcome, QuantumCircuit circuit, Run run, Case testCase) {
        SimulationResult result = Simulator.simulate(
            circuit,
            new SimulationOptions(run.shots(), run.seed(), run.maxQubits(), getNoise(run.noise())));
        outcome.put("shots", result.shots());
        outcome.put("seed", result.seed());
        addCounts(outcome, result.getCounts(), testCase);
    }

    private static NoiseModel getNoise(Noise noise) {
        if (noise == null) {
            return null;
        }
        return new NoiseModel(
            noise.bitFlip(),
            noise.phaseFlip(),
            noise.depolarizing(),
            noise.depolarizingTwoQubit(),
            0,
            noise.readout0As1(),
            noise.readout1As0(),
            getRelaxation(noise.relaxation()),
            List.of());
    }

    private static Relaxation getRelaxation(Cases.Times times) {
        return times == null ? null : new Relaxation(times.t1(), times.t2(), times.gateSeconds());
    }

    private static void addCounts(Map<String, Object> outcome, Map<String, Long> counts, Case testCase) {
        outcome.put("counts", toPairs(counts));
        HistogramOptions options =
            new HistogramOptions(testCase.histogram().scale(), getTheme(testCase.histogram()));
        outcome.put("histogram", Counts.drawHistogramSvg(counts, options));
        if (testCase.observable() != null) {
            try (SparsePauliOp observable = getObservable(testCase.observable())) {
                addObservable(outcome, observable);
                outcome.put("expectation_value_of_counts", Counts.getExpectationValue(counts, observable));
            }
        }
    }

    private static SparsePauliOp getObservable(List<List<JsonNode>> terms) {
        return SparsePauliOp.fromList(terms.stream()
            .map(term -> new PauliTerm(term.get(0).textValue(), term.get(1).doubleValue()))
            .toList());
    }

    private static void addObservable(Map<String, Object> outcome, SparsePauliOp observable) {
        outcome.put("observable", observable.toList().stream()
            .map(term -> List.of(term.label(), term.coefficient()))
            .toList());
        outcome.put("num_qubits_of_observable", observable.numQubits());
    }

    private static void addState(Map<String, Object> outcome, QuantumCircuit circuit, Case testCase) {
        try (Statevector state = Simulator.getStatevector(circuit)) {
            outcome.put("amplitudes", state.amplitudes().stream()
                .map(amplitude -> List.of(amplitude.real(), amplitude.imaginary()))
                .toList());
            outcome.put("probabilities", state.probabilities());
            outcome.put("probabilities_dict", toPairs(state.probabilitiesDict()));
            if (testCase.observable() != null) {
                try (SparsePauliOp observable = getObservable(testCase.observable())) {
                    addObservable(outcome, observable);
                    outcome.put("expectation_value_of_state", state.expectationValue(observable));
                }
            }
        }
    }

    /**
     * What a circuit is once it is fitted. Its program is not in it: the last digits of its angles differ
     * between processors.
     */
    private static Map<String, Object> fitCircuit(QuantumCircuit circuit, Fit fit, Case testCase) {
        TranspileOptions options =
            new TranspileOptions(fit.optimizationLevel(), fit.initialLayout(), fit.shouldResetQubits());
        Map<String, Object> outcome = new HashMap<>();
        try (Target target = getTarget(fit);
            FittedCircuit fitted = Transpiler.transpile(circuit, target, options)) {
            outcome.put("qubits", target.qubits());
            outcome.put("coupling_map", target.couplingMap().stream()
                .map(coupling -> List.of(coupling.qubit1(), coupling.qubit2()))
                .toList());
            outcome.put("initial_layout", fitted.initialLayout());
            outcome.put("final_layout", fitted.finalLayout());
            addSize(outcome, fitted.circuit());
            if (testCase.run() != null) {
                addRun(outcome, fitted.circuit(), testCase.run(), testCase);
            }
        }
        return outcome;
    }

    private static Target getTarget(Fit fit) {
        if (fit.deviceConfig() != null) {
            try {
                return Target.fromDeviceConfig(Files.readString(Cases.getPath(fit.deviceConfig())));
            } catch (IOException error) {
                throw new UncheckedIOException(error);
            }
        }
        List<Coupling> couplingMap = fit.couplingMap().stream()
            .map(pair -> new Coupling(pair.get(0), pair.get(1)))
            .toList();
        return new Target(fit.numQubits(), couplingMap, fit.basisGates());
    }

    private static Map<String, Object> describeError(AlqontrolException error) {
        String kind = switch (error.getKind()) {
            case INVALID_INPUT -> "invalid input";
            case UNSUPPORTED -> "unsupported";
            case INTERNAL_ERROR -> "internal error";
            case CONNECTION_ERROR -> "connection error";
            case TIMEOUT -> "timeout";
            case BACKEND_ERROR -> "backend error";
        };
        return Map.of(
            "kind", kind,
            "line", error.getLine(),
            "column", error.getColumn(),
            "message", error.getMessage());
    }
}
