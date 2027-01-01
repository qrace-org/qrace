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

namespace Qrace;

/// <summary>How a circuit is drawn as SVG.</summary>
public sealed record SvgOptions
{
    /// <summary>The most columns of the circuit a row has, or -1 for one row: 25 if left out.</summary>
    public int? Fold { get; init; }

    /// <summary>
    /// The most units a row is wide, before the drawing is scaled: as wide as its columns if left out.
    /// </summary>
    public double? Width { get; init; }

    /// <summary>How many times its own size the drawing is shown at: 1 if left out.</summary>
    public double? Scale { get; init; }

    /// <summary>The page it is made for: a light one if left out.</summary>
    public Theme? Theme { get; init; }
}
