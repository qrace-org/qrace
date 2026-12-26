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
import alqontrol.generated.AlqComplex;
import alqontrol.generated.AlqStatevector;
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

    private final AlqStatevector handle;
    private final int numQubits;

    Statevector(AlqStatevector handle) {
        this.handle = handle;
        numQubits = Math.toIntExact(AlqApi.statevectorNumQubits(handle));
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
        AlqComplex[] amplitudes = AlqApi.statevectorGetAmplitudes(getHandle());
        List<Complex> listed = new ArrayList<>(amplitudes.length);
        for (AlqComplex amplitude : amplitudes) {
            listed.add(toComplex(amplitude));
        }
        return Collections.unmodifiableList(listed);
    }

    /** Gives one amplitude: the one at {@code index} of {@link #amplitudes}, for a state of any size. */
    public Complex amplitude(int index) {
        return toComplex(AlqApi.statevectorGetAmplitude(getHandle(), Arguments.checkCount(index, "index")));
    }

    /** Gives how likely each value of the qubits is to be measured, at the index its amplitude has. */
    public double[] probabilities() {
        return AlqApi.statevectorGetProbabilities(getHandle());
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
        return AlqApi.statevectorExpectationValue(getHandle(), observable.getHandle());
    }

    /** Gives the memory of the state back now. */
    @Override
    public void close() {
        handle.close();
    }

    private AlqStatevector getHandle() {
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
            throw new AlqontrolException(message, ErrorKind.UNSUPPORTED, 0, 0);
        }
    }

    /** The digits of a value of the qubits, qubit 0 last. */
    private String getKey(int index) {
        String digits = Integer.toBinaryString(index);
        return "0".repeat(Math.max(0, numQubits - digits.length())) + digits;
    }

    private static Complex toComplex(AlqComplex amplitude) {
        return new Complex(amplitude.re(), amplitude.im());
    }
}
