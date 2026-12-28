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

package alqontrol.tests.utils;

import alqontrol.Algorithms;
import alqontrol.Counts;
import alqontrol.PauliTerm;
import alqontrol.Qasm;
import alqontrol.QuantumCircuit;
import alqontrol.SparsePauliOp;
import alqontrol.Target;
import java.util.List;
import java.util.Map;

/** A program whose first use of the package is the class it is given the name of. */
public final class FirstUse {
    /** The classes a program can start with: any other is given an object of one of them. */
    public static final List<String> CLASSES =
        List.of("Algorithms", "Counts", "Qasm", "QuantumCircuit", "SparsePauliOp", "Target");

    private FirstUse() {
    }

    /** Uses the class that the one argument names. */
    public static void main(String[] args) {
        switch (args[0]) {
            case "Algorithms" -> Algorithms.qft(1).close();
            case "Counts" -> Counts.drawHistogramSvg(Map.of("0", 1L));
            case "Qasm" -> Qasm.format("qubit q;");
            case "QuantumCircuit" -> new QuantumCircuit(1).close();
            case "SparsePauliOp" -> SparsePauliOp.fromList(List.of(new PauliTerm("Z", 1))).close();
            case "Target" -> new Target(1, List.of(), List.of()).close();
            default -> throw new IllegalArgumentException("no use of " + args[0]);
        }
    }
}
