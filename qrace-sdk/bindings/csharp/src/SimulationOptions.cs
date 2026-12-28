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

/// <summary>How a circuit is simulated.</summary>
public sealed record SimulationOptions
{
    /// <summary>How many times the circuit is run: 1024 if left out.</summary>
    public long? Shots { get; init; }

    /// <summary>What the random numbers start from: the same seed gives the same counts.</summary>
    public ulong? Seed { get; init; }

    /// <summary>
    /// The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out, whose state
    /// takes 4 GiB.
    /// </summary>
    public int? MaxQubits { get; init; }

    /// <summary>How noisy the qubits are. Without it, gates and measurements are exact.</summary>
    public NoiseModel? Noise { get; init; }
}
