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

namespace Qrace.Control;

/// <summary>How a twin is started.</summary>
public sealed record TwinOptions
{
    /// <summary>The name the wiring gives the cluster: <c>cluster</c> if left out.</summary>
    public string? Cluster { get; init; }

    /// <summary>The port the cluster listens on: a free one if left out.</summary>
    public int? Port { get; init; }

    /// <summary>What its noise starts from: the seed of the chip if left out.</summary>
    public ulong? Seed { get; init; }

    /// <summary>
    /// The module in a slot, where the wiring would have another. Any other slot the wiring names has the
    /// module it needs.
    /// </summary>
    public IReadOnlyDictionary<int, ModuleType>? Modules { get; init; }

    /// <summary>What the cluster says it is.</summary>
    public string? Idn { get; init; }

    /// <summary>Each further cluster of the wiring, by its name.</summary>
    public IReadOnlyDictionary<string, OtherCluster>? OtherClusters { get; init; }
}

/// <summary>A further cluster of a twin.</summary>
public sealed record OtherCluster
{
    /// <summary>The port it listens on: a free one if left out.</summary>
    public int? Port { get; init; }

    /// <summary>The module in a slot, where the wiring would have another.</summary>
    public IReadOnlyDictionary<int, ModuleType>? Modules { get; init; }
}
