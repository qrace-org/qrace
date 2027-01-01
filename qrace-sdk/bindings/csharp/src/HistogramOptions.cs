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

/// <summary>How counts are drawn.</summary>
public sealed record HistogramOptions
{
    /// <summary>How many times its own size the chart is shown at: 1 if left out.</summary>
    public double? Scale { get; init; }

    /// <summary>The page it is made for: a light one if left out.</summary>
    public Theme? Theme { get; init; }

    /// <summary>
    /// Whether a bar is as high as the part of the shots that had its key, and not as their count: not if left out.
    /// </summary>
    public bool? ShouldShowProbabilities { get; init; }
}
