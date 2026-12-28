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

/// <summary>How a circuit is fitted to a target.</summary>
public sealed record TranspileOptions
{
    /// <summary>How much is done to make the circuit short, from 0 to 3: 2 if left out.</summary>
    public int? OptimizationLevel { get; init; }

    /// <summary>The qubit of the target each qubit of the circuit starts on: chosen if left out.</summary>
    public IReadOnlyList<int>? InitialLayout { get; init; }

    /// <summary>
    /// Whether the circuit starts by resetting the qubits it uses, which a device starts a shot with as the
    /// last one left them: true if left out.
    /// </summary>
    public bool? ShouldResetQubits { get; init; }
}
