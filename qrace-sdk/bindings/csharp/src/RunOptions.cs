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

/// <summary>How circuits are run on a backend.</summary>
public sealed record RunOptions
{
    /// <summary>How many times each circuit is run: 1024 if left out.</summary>
    public long? Shots { get; init; }

    /// <summary>How far the backend works out what it measures: to the bits of each shot if left out.</summary>
    public MeasLevel? MeasLevel { get; init; }

    /// <summary>
    /// Whether each shot is sent or their mean. Points come of each shot if it is left out. The signal comes as
    /// the mean only, and bits of each shot only.
    /// </summary>
    public MeasReturnType? MeasReturn { get; init; }

    /// <summary>
    /// The id of the project whose time the job takes. A token that is for a project says it already.
    /// </summary>
    public string? ProjectId { get; init; }
}
