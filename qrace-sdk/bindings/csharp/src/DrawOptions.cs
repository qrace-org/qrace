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

/// <summary>How a circuit is drawn as text.</summary>
public sealed record DrawOptions
{
    /// <summary>The most characters a line has, or -1 for lines as long as the circuit: 80 if left out.</summary>
    public int? Fold { get; init; }
}
