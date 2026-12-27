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

import java.util.List;

/**
 * How noisy the qubits are, each number a chance from 0 to 1: {@code new NoiseModel().withBitFlip(0.01)}.
 *
 * @param bitFlip The chance that a gate flips a qubit it is on: an X after it.
 * @param phaseFlip The chance that a gate flips the phase of a qubit it is on: a Z after it.
 * @param depolarizing The chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.
 * @param depolarizingTwoQubit The same chance for a gate on two qubits or more, for each of its qubits.
 * @param depolarizingPair The chance that a gate on two qubits is followed by an error on the pair, each of the 15 as
 *     likely.
 * @param readout0As1 The chance that a qubit at 0 is read as 1.
 * @param readout1As0 The chance that a qubit at 1 is read as 0.
 * @param relaxation How a qubit loses its state as time passes, or null if it does not.
 * @param local The gates and qubits with noise of their own. Of several that fit, the last counts.
 */
public record NoiseModel(
    double bitFlip,
    double phaseFlip,
    double depolarizing,
    double depolarizingTwoQubit,
    double depolarizingPair,
    double readout0As1,
    double readout1As0,
    Relaxation relaxation,
    List<LocalNoise> local) {
    /** Makes a model of these numbers, with a copy of the list. */
    public NoiseModel {
        local = List.copyOf(local);
    }

    /** Makes a model of no noise, to add some to. */
    public NoiseModel() {
        this(0, 0, 0, 0, 0, 0, 0, null, List.of());
    }

    /** The same model with another {@link #bitFlip}. */
    public NoiseModel withBitFlip(double bitFlip) {
        return new NoiseModel(
            bitFlip, phaseFlip, depolarizing, depolarizingTwoQubit, depolarizingPair, readout0As1, readout1As0,
            relaxation, local);
    }

    /** The same model with another {@link #phaseFlip}. */
    public NoiseModel withPhaseFlip(double phaseFlip) {
        return new NoiseModel(
            bitFlip, phaseFlip, depolarizing, depolarizingTwoQubit, depolarizingPair, readout0As1, readout1As0,
            relaxation, local);
    }

    /** The same model with another {@link #depolarizing}. */
    public NoiseModel withDepolarizing(double depolarizing) {
        return new NoiseModel(
            bitFlip, phaseFlip, depolarizing, depolarizingTwoQubit, depolarizingPair, readout0As1, readout1As0,
            relaxation, local);
    }

    /** The same model with another {@link #depolarizingTwoQubit}. */
    public NoiseModel withDepolarizingTwoQubit(double depolarizingTwoQubit) {
        return new NoiseModel(
            bitFlip, phaseFlip, depolarizing, depolarizingTwoQubit, depolarizingPair, readout0As1, readout1As0,
            relaxation, local);
    }

    /** The same model with another {@link #depolarizingPair}. */
    public NoiseModel withDepolarizingPair(double depolarizingPair) {
        return new NoiseModel(
            bitFlip, phaseFlip, depolarizing, depolarizingTwoQubit, depolarizingPair, readout0As1, readout1As0,
            relaxation, local);
    }

    /** The same model with another {@link #readout0As1}. */
    public NoiseModel withReadout0As1(double readout0As1) {
        return new NoiseModel(
            bitFlip, phaseFlip, depolarizing, depolarizingTwoQubit, depolarizingPair, readout0As1, readout1As0,
            relaxation, local);
    }

    /** The same model with another {@link #readout1As0}. */
    public NoiseModel withReadout1As0(double readout1As0) {
        return new NoiseModel(
            bitFlip, phaseFlip, depolarizing, depolarizingTwoQubit, depolarizingPair, readout0As1, readout1As0,
            relaxation, local);
    }

    /** The same model with another {@link #relaxation}. */
    public NoiseModel withRelaxation(Relaxation relaxation) {
        return new NoiseModel(
            bitFlip, phaseFlip, depolarizing, depolarizingTwoQubit, depolarizingPair, readout0As1, readout1As0,
            relaxation, local);
    }

    /** The same model with another {@link #local}. */
    public NoiseModel withLocal(List<LocalNoise> local) {
        return new NoiseModel(
            bitFlip, phaseFlip, depolarizing, depolarizingTwoQubit, depolarizingPair, readout0As1, readout1As0,
            relaxation, local);
    }
}
