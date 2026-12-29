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

using Qrace.Generated;

namespace Qrace;

/// <summary>What a simulation measured.</summary>
public sealed class SimulationResult
{
    private readonly IReadOnlyDictionary<string, long> counts;

    internal SimulationResult(QraceSimulationResult handle)
    {
        using var handleOfCounts = QraceApi.SimulationResultGetCounts(handle);
        counts = Counts.Read(handleOfCounts);
        Shots = (long)QraceApi.SimulationResultGetShots(handle);
        Seed = QraceApi.SimulationResultGetSeed(handle);
    }

    /// <summary>How many times the circuit was run.</summary>
    public long Shots { get; }

    /// <summary>What the random numbers started from: given again, it gives the same counts again.</summary>
    public ulong Seed { get; }

    /// <summary>
    /// Gives how many shots measured each value of the bits, in the order of the values. A key has a
    /// character a bit, the first bit last.
    /// </summary>
    public IReadOnlyDictionary<string, long> GetCounts()
    {
        return counts;
    }
}
