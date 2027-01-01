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

package qrace.tests.utils;

import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.core.type.TypeReference;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.PropertyNamingStrategies;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.Objects;

/** The cases of {@code bindings/cases}, which every wrapper runs. A list that a case leaves out is empty. */
public final class Cases {
    /** Reads a name as {@code num_qubits} into {@code numQubits}. One that no record has is an error. */
    private static final ObjectMapper JSON =
        new ObjectMapper().setPropertyNamingStrategy(PropertyNamingStrategies.SNAKE_CASE);

    private Cases() {
    }

    /** Reads the cases: what is asked of the package. */
    public static List<Case> readCases() {
        return read("cases.json", new TypeReference<>() { });
    }

    /** Reads what each case gives, by its name. */
    public static Map<String, JsonNode> readExpected() {
        return read("expected.json", new TypeReference<>() { });
    }

    /** What a value is in JSON. */
    public static JsonNode toJson(Object value) {
        return JSON.valueToTree(value);
    }

    /** The path of a file that a case names. */
    public static Path getPath(String name) {
        return Repository.getPath("bindings/cases/" + name);
    }

    private static <T> T read(String name, TypeReference<T> type) {
        try {
            return JSON.readValue(Files.readString(getPath(name)), type);
        } catch (IOException error) {
            throw new UncheckedIOException(error);
        }
    }

    private static <T> List<T> orNone(List<T> list) {
        return Objects.requireNonNullElse(list, List.of());
    }

    /** A circuit, and what is asked of it. */
    public record Case(
        String name,
        Size circuit,
        String qasm,
        String qasmFile,
        Algorithm algorithm,
        Search search,
        boolean isFormatted,
        boolean isConverted,
        List<Call> calls,
        List<Call> callsOnCopy,
        List<Combination> combinations,
        Map<String, Double> values,
        List<Drawing> drawings,
        Run run,
        Fit fit,
        Map<String, double[]> measured,
        List<List<JsonNode>> counts,
        Drawing histogram,
        boolean hasState,
        boolean hasExpectationValue,
        boolean hasGradient,
        List<List<JsonNode>> observable) {
        public Case {
            circuit = Objects.requireNonNullElse(circuit, new Size(0, 0));
            calls = orNone(calls);
            callsOnCopy = orNone(callsOnCopy);
            combinations = orNone(combinations);
            values = Objects.requireNonNullElse(values, Map.of());
            drawings = orNone(drawings);
            histogram = Objects.requireNonNullElse(histogram, new Drawing(null, null, null, null, null, null));
        }
    }

    /** How many qubits and bits a circuit is made with. */
    public record Size(int qubits, int clbits) {
    }

    /** A ready-made circuit, and its arguments. A circuit among them is a program. */
    public record Algorithm(
        String name,
        int numQubits,
        String unitary,
        List<String> markedStates,
        String oracle,
        String statePreparation,
        String entanglement,
        Integer reps,
        List<List<JsonNode>> costOperator,
        List<List<Double>> amplitudes) {
    }

    /** A search whose best number of steps is asked for. */
    public record Search(long numSolutions, int numQubits) {
    }

    /** A method of a circuit that changes it, and its arguments. */
    public record Call(
        String method,
        List<Double> params,
        List<Integer> qubits,
        List<Integer> clbits,
        String unit,
        int size,
        String name) {
        public Call {
            params = orNone(params);
            qubits = orNone(qubits);
            clbits = orNone(clbits);
        }
    }

    /** A method of a circuit that gives another. */
    public record Combination(
        String method,
        String qasm,
        List<Integer> qubits,
        List<Integer> clbits,
        int numCtrlQubits,
        int exponent) {
        public Combination {
            qubits = orNone(qubits);
            clbits = orNone(clbits);
        }
    }

    /** The options of a drawing. What is null is left out. */
    public record Drawing(
        String output,
        Integer fold,
        Double width,
        Double scale,
        String theme,
        Boolean shouldShowProbabilities) {
    }

    /** The options of a simulation. */
    public record Run(long shots, long seed, Integer maxQubits, Noise noise) {
    }

    /** A noise model. */
    public record Noise(
        double bitFlip,
        double phaseFlip,
        double depolarizing,
        double depolarizingTwoQubit,
        @JsonProperty("readout_0_as_1") double readout0As1,
        @JsonProperty("readout_1_as_0") double readout1As0,
        Times relaxation) {
    }

    /** The times of a relaxation. */
    public record Times(double t1, double t2, double gateSeconds) {
    }

    /** A device, and how a circuit is fitted to it. */
    public record Fit(
        int numQubits,
        List<List<Integer>> couplingMap,
        List<String> basisGates,
        String deviceConfig,
        Integer optimizationLevel,
        List<Integer> initialLayout,
        Boolean shouldResetQubits) {
        public Fit {
            couplingMap = orNone(couplingMap);
            basisGates = orNone(basisGates);
        }
    }
}
