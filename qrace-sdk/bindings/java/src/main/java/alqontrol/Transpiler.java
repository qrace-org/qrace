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
import alqontrol.generated.AlqFittedCircuit;
import alqontrol.generated.AlqTarget;
import alqontrol.generated.AlqTranspileOptions;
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
            AlqTarget device = AlqApi.targetCopy(target.getHandle());
            AlqTranspileOptions handleOfOptions = AlqApi.transpileOptionsNew()) {
            writeOptions(options, handleOfOptions);
            try (AlqFittedCircuit fitted = AlqApi.transpile(copy.getHandle(), device, handleOfOptions)) {
                return new FittedCircuit(
                    new QuantumCircuit(AlqApi.fittedCircuitGetCircuit(fitted)),
                    Target.toList(AlqApi.fittedCircuitGetInitialLayout(fitted)),
                    Target.toList(AlqApi.fittedCircuitGetFinalLayout(fitted)));
            }
        }
    }

    private static void writeOptions(TranspileOptions options, AlqTranspileOptions handle) {
        if (options.optimizationLevel() != null) {
            int level = options.optimizationLevel();
            if (level < 0 || level > MAX_OPTIMIZATION_LEVEL) {
                throw new IllegalArgumentException(
                    "optimizationLevel is from 0 to " + MAX_OPTIMIZATION_LEVEL + ", and not " + level);
            }
            AlqApi.transpileOptionsSetOptimizationLevel(handle, level);
        }
        if (options.initialLayout() != null) {
            long[] qubits = Arguments.checkCounts(options.initialLayout(), "initialLayout", "a qubit of the layout");
            AlqApi.transpileOptionsSetInitialLayout(handle, qubits);
        }
        if (options.shouldResetQubits() != null) {
            AlqApi.transpileOptionsSetShouldResetQubits(handle, options.shouldResetQubits());
        }
    }
}
