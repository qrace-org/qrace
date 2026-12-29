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

package qrace;

import qrace.generated.QraceApi;
import qrace.generated.QraceComplex;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;

/** Ready-made circuits: the parts that quantum algorithms are put together from. */
public final class Algorithms {
    /** How many layers an ansatz for VQE has unless told otherwise, as in Qiskit. */
    private static final int DEFAULT_REPS = 3;

    static {
        NativeLibrary.load();
    }

    private Algorithms() {
    }

    /** Makes the quantum Fourier transform. Its {@code inverse()} undoes it. */
    public static QuantumCircuit qft(int numQubits) {
        return new QuantumCircuit(QraceApi.qft(Arguments.checkCount(numQubits, "numQubits")));
    }

    /**
     * Makes the circuit that finds how far {@code unitary} turns the phase of a state. The first
     * {@code numEvaluationQubits} qubits are measured afterwards: the number they make, of 2 to the power of
     * how many they are, is the part of a whole turn. The qubits of the unitary follow them.
     */
    public static QuantumCircuit phaseEstimation(int numEvaluationQubits, QuantumCircuit unitary) {
        int count = Arguments.checkCount(numEvaluationQubits, "numEvaluationQubits");
        Objects.requireNonNull(unitary, "unitary");
        return new QuantumCircuit(QraceApi.phaseEstimation(count, unitary.getHandle()));
    }

    /**
     * Makes what marks the values a search looks for, each written as a key of counts is, qubit 0 last:
     * {@code groverOracle(List.of("011"))}.
     */
    public static QuantumCircuit groverOracle(List<String> markedStates) {
        Objects.requireNonNull(markedStates, "markedStates");
        List<String> states = new ArrayList<>();
        for (String state : markedStates) {
            states.add(Arguments.checkText(state, "markedStates"));
        }
        return new QuantumCircuit(QraceApi.groverOracle(states.toArray(String[]::new)));
    }

    /** Makes one step of Grover's search, which starts from every value alike. */
    public static QuantumCircuit groverOperator(QuantumCircuit oracle) {
        Objects.requireNonNull(oracle, "oracle");
        return new QuantumCircuit(QraceApi.groverOperator(oracle.getHandle(), null));
    }

    /**
     * Makes one step of Grover's search, which starts from what {@code statePreparation} makes of qubits
     * at 0.
     */
    public static QuantumCircuit groverOperator(QuantumCircuit oracle, QuantumCircuit statePreparation) {
        Objects.requireNonNull(oracle, "oracle");
        Objects.requireNonNull(statePreparation, "statePreparation");
        return new QuantumCircuit(QraceApi.groverOperator(oracle.getHandle(), statePreparation.getHandle()));
    }

    /**
     * Works out how many steps of a search make a marked value most likely, where {@code numSolutions} of the
     * values of {@code numQubits} qubits are marked and the search starts from every value alike.
     */
    public static int optimalNumIterations(long numSolutions, int numQubits) {
        if (numSolutions < 0) {
            throw new IllegalArgumentException("numSolutions is a number from 0, and not " + numSolutions);
        }
        int count = Arguments.checkCount(numQubits, "numQubits");
        return Math.toIntExact(QraceApi.optimalNumIterations(numSolutions, count));
    }

    /** Makes an ansatz for VQE, of real amplitudes, with 3 layers of reverse linear entanglement. */
    public static QuantumCircuit realAmplitudes(int numQubits) {
        return realAmplitudes(numQubits, Entanglement.REVERSE_LINEAR, DEFAULT_REPS);
    }

    /**
     * Makes an ansatz for VQE, of real amplitudes: {@code ry} on each qubit, {@code reps} times followed by a
     * layer of {@code cx} and {@code ry} again. Its parameters are {@code theta_0} and on.
     */
    public static QuantumCircuit realAmplitudes(int numQubits, Entanglement entanglement, int reps) {
        int count = Arguments.checkCount(numQubits, "numQubits");
        Objects.requireNonNull(entanglement, "entanglement");
        int layers = Arguments.checkCount(reps, "reps");
        return new QuantumCircuit(QraceApi.realAmplitudes(count, entanglement.nativeEntanglement, layers));
    }

    /** Makes an ansatz for VQE, of any amplitudes, with 3 layers of reverse linear entanglement. */
    public static QuantumCircuit efficientSu2(int numQubits) {
        return efficientSu2(numQubits, Entanglement.REVERSE_LINEAR, DEFAULT_REPS);
    }

    /**
     * Makes an ansatz as {@link #realAmplitudes(int, Entanglement, int)} does, with an {@code rz} on each
     * qubit after each layer of {@code ry}.
     */
    public static QuantumCircuit efficientSu2(int numQubits, Entanglement entanglement, int reps) {
        int count = Arguments.checkCount(numQubits, "numQubits");
        Objects.requireNonNull(entanglement, "entanglement");
        int layers = Arguments.checkCount(reps, "reps");
        return new QuantumCircuit(QraceApi.efficientSu2(count, entanglement.nativeEntanglement, layers));
    }

    /** Makes the ansatz of QAOA, of one layer, for a cost to make the least. */
    public static QuantumCircuit qaoaAnsatz(SparsePauliOp costOperator) {
        return qaoaAnsatz(costOperator, 1);
    }

    /**
     * Makes the ansatz of QAOA for a cost to make the least. Its parameters are {@code beta_0} and on, and
     * then {@code gamma_0} and on, {@code reps} of each.
     */
    public static QuantumCircuit qaoaAnsatz(SparsePauliOp costOperator, int reps) {
        Objects.requireNonNull(costOperator, "costOperator");
        int layers = Arguments.checkCount(reps, "reps");
        return new QuantumCircuit(QraceApi.qaoaAnsatz(costOperator.getHandle(), layers));
    }

    /**
     * Makes the sum of two numbers: {@code b} becomes {@code a + b}. The registers are {@code a} and
     * {@code b}, of {@code numStateQubits} each, {@code carry} and {@code helper}, of one each.
     */
    public static QuantumCircuit adder(int numStateQubits) {
        return new QuantumCircuit(QraceApi.adder(Arguments.checkCount(numStateQubits, "numStateQubits")));
    }

    /**
     * Makes the product of two numbers: {@code product} becomes {@code a * b}. The registers are {@code a}
     * and {@code b}, of {@code numStateQubits} each, {@code product}, twice as long, and {@code helper}, of
     * one.
     */
    public static QuantumCircuit multiplier(int numStateQubits) {
        return new QuantumCircuit(QraceApi.multiplier(Arguments.checkCount(numStateQubits, "numStateQubits")));
    }

    /**
     * Makes a given state of qubits at 0:
     * {@code prepareState(List.of(new Complex(0.6, 0), new Complex(0, 0.8)))}. It has an amplitude for each
     * value of the qubits, as {@link Statevector#amplitudes} gives them.
     */
    public static QuantumCircuit prepareState(List<Complex> amplitudes) {
        Objects.requireNonNull(amplitudes, "amplitudes");
        List<QraceComplex> state = new ArrayList<>();
        for (Complex amplitude : amplitudes) {
            Objects.requireNonNull(amplitude, "amplitudes");
            state.add(new QraceComplex(amplitude.real(), amplitude.imaginary()));
        }
        return new QuantumCircuit(QraceApi.prepareState(state.toArray(QraceComplex[]::new)));
    }
}
