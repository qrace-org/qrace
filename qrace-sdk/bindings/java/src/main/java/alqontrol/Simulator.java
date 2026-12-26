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
import alqontrol.generated.AlqNoiseModel;
import alqontrol.generated.AlqSimulationOptions;
import alqontrol.generated.AlqSimulationResult;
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
        AlqApi.noiseModelSetReadout0As1(handle, noise.readout0As1());
        AlqApi.noiseModelSetReadout1As0(handle, noise.readout1As0());
        if (noise.relaxation() != null) {
            Relaxation relaxation = noise.relaxation();
            AlqApi.noiseModelSetRelaxation(handle, relaxation.t1(), relaxation.t2(), relaxation.gateSeconds());
        }
    }
}
