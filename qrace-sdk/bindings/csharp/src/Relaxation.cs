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

/// <summary>How a qubit loses its state as time passes, in seconds.</summary>
public sealed record Relaxation
{
    /// <summary>How long a qubit at 1 takes to fall to 0.</summary>
    public required double T1 { get; init; }

    /// <summary>How long the phase between 0 and 1 takes to fade: at most twice <see cref="T1"/>.</summary>
    public required double T2 { get; init; }

    /// <summary>How long a gate lasts.</summary>
    public required double GateSeconds { get; init; }
}
