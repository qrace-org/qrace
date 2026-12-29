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
import qrace.generated.QraceCounts;
import qrace.generated.QraceMeasuredState;
import qrace.generated.QraceStatevector;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Objects;
import java.util.SortedMap;
import java.util.TreeMap;

/**
 * The state a circuit leaves its qubits in, from {@link Simulator#getStatevector}.
 *
 * <p>It holds 16 bytes for each of its 2ⁿ amplitudes, outside the memory of Java, which does not know how much
 * that is: use it in a {@code try}.
 */
public final class Statevector implements AutoCloseable {
    /** The most qubits a state may have to be given as an object for each value: about a million. */
    private static final int MAX_LISTED_QUBITS = 20;

    private final QraceStatevector handle;
    private final int numQubits;

    Statevector(QraceStatevector handle) {
        this.handle = handle;
        numQubits = Math.toIntExact(QraceApi.statevectorNumQubits(handle));
    }

    /**
     * Makes a state with a letter a qubit, qubit 0 last: {@code 0}, {@code 1}, {@code +} for {@code h} of a 0,
     * {@code -} for {@code h} of a 1, and {@code r} and {@code l} for those with an {@code s} after the {@code h}.
     */
    public static Statevector fromLabel(String label) {
        return new Statevector(QraceApi.statevectorFromLabel(Arguments.checkText(label, "label")));
    }

    /** How many qubits the state is of. */
    public int numQubits() {
        return numQubits;
    }

    /**
     * Gives the amplitude of each value of the qubits, at the index the value is as a number: bit q of the
     * index is qubit q. For a state of 20 qubits at most.
     */
    public List<Complex> amplitudes() {
        checkIsListed("amplitudes");
        QraceComplex[] amplitudes = QraceApi.statevectorGetAmplitudes(getHandle());
        List<Complex> listed = new ArrayList<>(amplitudes.length);
        for (QraceComplex amplitude : amplitudes) {
            listed.add(toComplex(amplitude));
        }
        return Collections.unmodifiableList(listed);
    }

    /** Gives one amplitude: the one at {@code index} of {@link #amplitudes}, for a state of any size. */
    public Complex amplitude(int index) {
        return toComplex(QraceApi.statevectorGetAmplitude(getHandle(), Arguments.checkCount(index, "index")));
    }

    /** Gives how likely each value of the qubits is to be measured, at the index its amplitude has. */
    public double[] probabilities() {
        return QraceApi.statevectorGetProbabilities(getHandle());
    }

    /**
     * Gives how likely each value of the qubits is to be measured, by the value as a key of counts writes
     * it: qubit 0 last. A value that is never measured is left out. For a state of 20 qubits at most.
     */
    public SortedMap<String, Double> probabilitiesDict() {
        checkIsListed("probabilitiesDict");
        SortedMap<String, Double> likely = new TreeMap<>();
        double[] probabilities = probabilities();
        for (int index = 0; index < probabilities.length; index++) {
            if (probabilities[index] > 0) {
                likely.put(getKey(index), probabilities[index]);
            }
        }
        return Collections.unmodifiableSortedMap(likely);
    }

    /** Gives what the state is expected to measure of an observable: its mean over many shots. */
    public double expectationValue(SparsePauliOp observable) {
        Objects.requireNonNull(observable, "observable");
        return QraceApi.statevectorExpectationValue(getHandle(), observable.getHandle());
    }

    /**
     * Gives the state that a circuit leaves of this one, which stays as it is. The circuit is on as many qubits,
     * and neither measures nor resets one.
     */
    public Statevector evolve(QuantumCircuit circuit) {
        Objects.requireNonNull(circuit, "circuit");
        try (QuantumCircuit copy = circuit.copy()) {
            return new Statevector(QraceApi.statevectorEvolve(getHandle(), copy.getHandle()));
        }
    }

    /** Measures every qubit of some copies of the state, and counts what they were. */
    public SortedMap<String, Long> sampleCounts(long shots) {
        return readSamples(shots, null);
    }

    /** Does as {@link #sampleCounts(long)}. The same seed gives the same counts. */
    public SortedMap<String, Long> sampleCounts(long shots, long seed) {
        return readSamples(shots, seed);
    }

    /** Measures every qubit, and gives what they were and the state after that. This one stays as it is. */
    public Measurement measure() {
        return measureQubits(List.of(), null);
    }

    /**
     * Measures some qubits, or every one if the list is empty, and gives what they were and the state after that.
     * This one stays as it is.
     */
    public Measurement measure(List<Integer> qubits) {
        return measureQubits(qubits, null);
    }

    /** Does as {@link #measure(List)}. The same seed gives the same value. */
    public Measurement measure(List<Integer> qubits, long seed) {
        return measureQubits(qubits, seed);
    }

    /**
     * What some qubits were measured as, and the state after that.
     *
     * @param value What they were, as a key of counts writes it: the first that was measured last.
     * @param state The state after that, to use in a {@code try}.
     */
    public record Measurement(String value, Statevector state) {
    }

    /** Gives the memory of the state back now. */
    @Override
    public void close() {
        handle.close();
    }

    private SortedMap<String, Long> readSamples(long shots, Long seed) {
        if (shots < 0) {
            throw new IllegalArgumentException("shots is a number from 0, and not " + shots);
        }
        try (QraceCounts counts = QraceApi.statevectorSampleCounts(getHandle(), shots, seed)) {
            return Counts.read(counts);
        }
    }

    private Measurement measureQubits(List<Integer> qubits, Long seed) {
        long[] places = Arguments.checkCounts(qubits, "qubits", "a qubit to measure");
        try (QraceMeasuredState measured = QraceApi.statevectorMeasure(getHandle(), places, seed)) {
            Statevector state = new Statevector(QraceApi.measuredStateGetStatevector(measured));
            return new Measurement(QraceApi.measuredStateGetValue(measured), state);
        }
    }

    private QraceStatevector getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the state is closed");
        }
        return handle;
    }

    /** Refuses a state whose values, each as an object, would fill the memory. */
    private void checkIsListed(String method) {
        if (numQubits > MAX_LISTED_QUBITS) {
            String message = "unsupported: " + method + "() is for " + MAX_LISTED_QUBITS
                + " qubits at most, and the state has " + numQubits
                + ": use probabilities(), or amplitude(index) for one";
            throw new QraceException(message, ErrorKind.UNSUPPORTED, 0, 0);
        }
    }

    /** The digits of a value of the qubits, qubit 0 last. */
    private String getKey(int index) {
        String digits = Integer.toBinaryString(index);
        return "0".repeat(Math.max(0, numQubits - digits.length())) + digits;
    }

    private static Complex toComplex(QraceComplex amplitude) {
        return new Complex(amplitude.re(), amplitude.im());
    }
}
