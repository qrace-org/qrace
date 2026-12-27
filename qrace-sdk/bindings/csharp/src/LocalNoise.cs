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

/// <summary>The noise of some gates or qubits, in place of that of the model it is in.</summary>
public sealed record LocalNoise
{
    /// <summary>
    /// The name of the gates it is for, such as <c>cx</c>: every gate if left out, and qubits that wait or are read.
    /// </summary>
    public string? Gate { get; init; }

    /// <summary>
    /// None for every qubit, one for that qubit, and several for the gates on exactly those.
    /// </summary>
    public IReadOnlyList<int> Qubits { get; init; } = [];

    /// <summary>
    /// What goes wrong with them. It has no <see cref="NoiseModel.Local"/> of its own.
    /// </summary>
    public required NoiseModel Noise { get; init; }
}
