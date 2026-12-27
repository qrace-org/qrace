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

package alqontrol;

import alqontrol.generated.AlqApi;
import alqontrol.generated.AlqGradient;
import alqontrol.generated.AlqNoiseModel;
import alqontrol.generated.AlqSimulationOptions;
import alqontrol.generated.AlqSimulationResult;
import alqontrol.generated.AlqSparsePauliOp;
import java.util.Map;
import java.util.Objects;

/** Runs circuits on a simulator of qubits, in the memory of this computer. */
public final class Simulator {
    private Simulator() {
    }

    /** Runs a circuit 1024 times and counts what its bits were at the end of each. */
    public static SimulationResult simulate(QuantumCircuit circuit) {
        return simulate(circuit, new SimulationOptions());
    }

    /** Runs a circuit some times and counts what its bits were at the end of each. */
    public static SimulationResult simulate(QuantumCircuit circuit, SimulationOptions options) {
        Objects.requireNonNull(circuit, "circuit");
        Objects.requireNonNull(options, "options");
        // A circuit is used by one call at a time: a copy leaves this one to other threads.
        try (QuantumCircuit copy = circuit.copy();
            AlqSimulationOptions handleOfOptions = AlqApi.simulationOptionsNew()) {
            writeOptions(options, handleOfOptions);
            try (AlqSimulationResult result = AlqApi.simulate(copy.getHandle(), handleOfOptions)) {
                return new SimulationResult(result);
            }
        }
    }

    /** Gives the state a circuit that neither measures nor resets leaves, with exact gates: 28 qubits at most. */
    public static Statevector getStatevector(QuantumCircuit circuit) {
        Objects.requireNonNull(circuit, "circuit");
        try (QuantumCircuit copy = circuit.copy()) {
            return new Statevector(AlqApi.getStatevector(copy.getHandle()));
        }
    }

    /**
     * Works out what an observable is expected to measure of the state a circuit leaves: its mean over many
     * shots, exactly.
     *
     * <p>The circuit neither measures nor resets, and uses 28 qubits at most, or 10,000 if its gates are
     * Clifford gates alone, as {@code h}, {@code s} and {@code cx} are.
     */
    public static double getExpectationValue(QuantumCircuit circuit, SparsePauliOp observable) {
        Objects.requireNonNull(circuit, "circuit");
        Objects.requireNonNull(observable, "observable");
        try (QuantumCircuit copy = circuit.copy();
            AlqSparsePauliOp copyOfObservable = AlqApi.sparsePauliOpCopy(observable.getHandle())) {
            return AlqApi.getExpectationValue(copy.getHandle(), copyOfObservable);
        }
    }

    /**
     * Works out what an observable is expected to measure on noisy qubits: the mean of what the state of each
     * shot of the options is expected to, which is as close as the shots are many.
     *
     * <p>The circuit may measure and reset as it goes, and what it leaves is then the state after that.
     */
    public static double estimateExpectationValue(
        QuantumCircuit circuit, SparsePauliOp observable, SimulationOptions options) {
        Objects.requireNonNull(circuit, "circuit");
        Objects.requireNonNull(observable, "observable");
        Objects.requireNonNull(options, "options");
        try (QuantumCircuit copy = circuit.copy();
            AlqSparsePauliOp copyOfObservable = AlqApi.sparsePauliOpCopy(observable.getHandle());
            AlqSimulationOptions handleOfOptions = AlqApi.simulationOptionsNew()) {
            writeOptions(options, handleOfOptions);
            return AlqApi.estimateExpectationValue(copy.getHandle(), copyOfObservable, handleOfOptions);
        }
    }

    /**
     * Works out how fast the value of an observable that a circuit is expected to measure grows with each of
     * its parameters, where they have these values: a number a parameter, in the order of
     * {@link QuantumCircuit#parameters}.
     *
     * <p>The circuit neither measures nor resets, and is run once forward and once back however many
     * parameters it has.
     */
    public static double[] getGradient(
        QuantumCircuit circuit, Map<String, Double> values, SparsePauliOp observable) {
        Objects.requireNonNull(circuit, "circuit");
        Arguments.NamedNumbers assigned = Arguments.checkNamedNumbers(values, "values");
        Objects.requireNonNull(observable, "observable");
        try (QuantumCircuit copy = circuit.copy();
            AlqSparsePauliOp copyOfObservable = AlqApi.sparsePauliOpCopy(observable.getHandle());
            AlqGradient gradient =
                AlqApi.getGradient(copy.getHandle(), assigned.names(), assigned.numbers(), copyOfObservable)) {
            return AlqApi.gradientGetValues(gradient);
        }
    }

    private static void writeOptions(SimulationOptions options, AlqSimulationOptions handle) {
        if (options.shots() != null) {
            if (options.shots() < 0) {
                throw new IllegalArgumentException("shots is a number from 0, and not " + options.shots());
            }
            AlqApi.simulationOptionsSetShots(handle, options.shots());
        }
        if (options.seed() != null) {
            AlqApi.simulationOptionsSetSeed(handle, options.seed());
        }
        if (options.maxQubits() != null) {
            AlqApi.simulationOptionsSetMaxQubits(handle, Arguments.checkCount(options.maxQubits(), "maxQubits"));
        }
        if (options.noise() != null) {
            try (AlqNoiseModel handleOfNoise = AlqApi.noiseModelNew()) {
                writeNoise(options.noise(), handleOfNoise);
                AlqApi.simulationOptionsSetNoise(handle, handleOfNoise);
            }
        }
    }

    private static void writeNoise(NoiseModel noise, AlqNoiseModel handle) {
        AlqApi.noiseModelSetBitFlip(handle, noise.bitFlip());
        AlqApi.noiseModelSetPhaseFlip(handle, noise.phaseFlip());
        AlqApi.noiseModelSetDepolarizing(handle, noise.depolarizing());
        AlqApi.noiseModelSetDepolarizingTwoQubit(handle, noise.depolarizingTwoQubit());
        AlqApi.noiseModelSetDepolarizingPair(handle, noise.depolarizingPair());
        AlqApi.noiseModelSetReadout0As1(handle, noise.readout0As1());
        AlqApi.noiseModelSetReadout1As0(handle, noise.readout1As0());
        if (noise.relaxation() != null) {
            Relaxation relaxation = noise.relaxation();
            AlqApi.noiseModelSetRelaxation(handle, relaxation.t1(), relaxation.t2(), relaxation.gateSeconds());
        }
        for (LocalNoise local : noise.local()) {
            long[] qubits = Arguments.checkCounts(local.qubits(), "qubits", "a qubit with noise");
            try (AlqNoiseModel handleOfLocal = AlqApi.noiseModelNew()) {
                writeNoise(local.noise(), handleOfLocal);
                AlqApi.noiseModelAddLocal(handle, local.gate(), qubits, handleOfLocal);
            }
        }
    }
}
