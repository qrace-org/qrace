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
import qrace.generated.QraceFittedCircuit;
import qrace.generated.QraceTarget;
import qrace.generated.QraceTranspileOptions;
import java.util.Objects;

/** Fits circuits to a device. */
public final class Transpiler {
    private static final int MAX_OPTIMIZATION_LEVEL = 3;

    private Transpiler() {
    }

    /**
     * Fits a circuit to a device: gives one that does the same with the gates of the target only, on qubits
     * it couples.
     */
    public static FittedCircuit transpile(QuantumCircuit circuit, Target target) {
        return transpile(circuit, target, new TranspileOptions());
    }

    /**
     * Fits a circuit to a device: gives one that does the same with the gates of the target only, on qubits
     * it couples.
     */
    public static FittedCircuit transpile(QuantumCircuit circuit, Target target, TranspileOptions options) {
        Objects.requireNonNull(circuit, "circuit");
        Objects.requireNonNull(target, "target");
        Objects.requireNonNull(options, "options");
        // Each is used by one call at a time: copies leave these to other threads.
        try (QuantumCircuit copy = circuit.copy();
            QraceTarget device = QraceApi.targetCopy(target.getHandle());
            QraceTranspileOptions handleOfOptions = QraceApi.transpileOptionsNew()) {
            writeOptions(options, handleOfOptions);
            try (QraceFittedCircuit fitted = QraceApi.transpile(copy.getHandle(), device, handleOfOptions)) {
                return new FittedCircuit(
                    new QuantumCircuit(QraceApi.fittedCircuitGetCircuit(fitted)),
                    Target.toList(QraceApi.fittedCircuitGetInitialLayout(fitted)),
                    Target.toList(QraceApi.fittedCircuitGetFinalLayout(fitted)));
            }
        }
    }

    private static void writeOptions(TranspileOptions options, QraceTranspileOptions handle) {
        if (options.optimizationLevel() != null) {
            int level = options.optimizationLevel();
            if (level < 0 || level > MAX_OPTIMIZATION_LEVEL) {
                throw new IllegalArgumentException(
                    "optimizationLevel is from 0 to " + MAX_OPTIMIZATION_LEVEL + ", and not " + level);
            }
            QraceApi.transpileOptionsSetOptimizationLevel(handle, level);
        }
        if (options.initialLayout() != null) {
            long[] qubits = Arguments.checkCounts(options.initialLayout(), "initialLayout", "a qubit of the layout");
            QraceApi.transpileOptionsSetInitialLayout(handle, qubits);
        }
        if (options.shouldResetQubits() != null) {
            QraceApi.transpileOptionsSetShouldResetQubits(handle, options.shouldResetQubits());
        }
    }
}
