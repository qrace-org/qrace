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
import qrace.generated.QracePauliTerm;
import qrace.generated.QraceSparsePauliOp;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;

/** An observable: what is asked of a state or of counts, as a sum of Pauli strings. */
public final class SparsePauliOp implements AutoCloseable {
    static {
        NativeLibrary.load();
    }

    private final QraceSparsePauliOp handle;

    private SparsePauliOp(QraceSparsePauliOp handle) {
        this.handle = handle;
    }

    /**
     * Makes the sum of Pauli strings, each with the number it is multiplied by:
     * {@code SparsePauliOp.fromList(List.of(new PauliTerm("ZZ", 1), new PauliTerm("XX", 0.5)))}.
     */
    public static SparsePauliOp fromList(List<PauliTerm> list) {
        Objects.requireNonNull(list, "list");
        List<String> labels = new ArrayList<>();
        List<Double> coefficients = new ArrayList<>();
        for (PauliTerm term : list) {
            Objects.requireNonNull(term, "list");
            labels.add(Arguments.checkText(term.label(), "list"));
            coefficients.add(term.coefficient());
        }
        return new SparsePauliOp(QraceApi.sparsePauliOpFromList(
            labels.toArray(String[]::new),
            Arguments.checkNumbers(coefficients, "list")));
    }

    /** How many qubits the observable is on. */
    public int numQubits() {
        return Math.toIntExact(QraceApi.sparsePauliOpNumQubits(getHandle()));
    }

    /** Lists the Pauli strings with their numbers, as {@link #fromList} takes them. */
    public List<PauliTerm> toList() {
        List<PauliTerm> list = new ArrayList<>();
        long termCount = QraceApi.sparsePauliOpGetTermCount(getHandle());
        for (long index = 0; index < termCount; index++) {
            QracePauliTerm term = QraceApi.sparsePauliOpGetTerm(getHandle(), index);
            list.add(new PauliTerm(term.label(), term.coefficient()));
        }
        return List.copyOf(list);
    }

    /** Gives the memory of the observable back now. */
    @Override
    public void close() {
        handle.close();
    }

    QraceSparsePauliOp getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the observable is closed");
        }
        return handle;
    }
}
