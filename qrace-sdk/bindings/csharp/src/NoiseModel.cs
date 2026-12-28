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

namespace Alqontrol;

/// <summary>
/// What goes wrong with the qubits, and how often. A chance is from 0 to 1, and 0 if left out.
/// </summary>
public sealed record NoiseModel
{
    /// <summary>The chance that a gate flips a qubit it is on: an X after it.</summary>
    public double BitFlip { get; init; }

    /// <summary>The chance that a gate flips the phase of a qubit it is on: a Z after it.</summary>
    public double PhaseFlip { get; init; }

    /// <summary>The chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.</summary>
    public double Depolarizing { get; init; }

    /// <summary>The same chance for a gate on two qubits or more, for each of its qubits.</summary>
    public double DepolarizingTwoQubit { get; init; }

    /// <summary>
    /// The chance that a gate on two qubits is followed by an error on the pair, each of the 15 as likely.
    /// </summary>
    public double DepolarizingPair { get; init; }

    /// <summary>The chance that a qubit at 0 is read as 1.</summary>
    public double Readout0As1 { get; init; }

    /// <summary>The chance that a qubit at 1 is read as 0.</summary>
    public double Readout1As0 { get; init; }

    /// <summary>How a qubit loses its state as time passes: it does not if left out.</summary>
    public Relaxation? Relaxation { get; init; }

    /// <summary>The gates and qubits with noise of their own. Of several that fit, the last counts.</summary>
    public IReadOnlyList<LocalNoise> Local { get; init; } = [];
}
