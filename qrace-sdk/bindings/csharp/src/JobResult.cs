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

using Alqontrol.Generated;

namespace Alqontrol;

/// <summary>What the circuits of a job measured.</summary>
public sealed class JobResult
{
    private readonly IReadOnlyList<IReadOnlyDictionary<string, long>> counts;

    internal JobResult(AlqJobResult handle)
    {
        Shots = (long)AlqApi.JobResultGetShots(handle);
        var countsOfCircuits = new List<IReadOnlyDictionary<string, long>>();
        var circuitCount = AlqApi.JobResultGetCircuitCount(handle);
        for (nuint index = 0; index < circuitCount; index++)
        {
            using var handleOfCounts = AlqApi.JobResultGetCounts(handle, index);
            countsOfCircuits.Add(Counts.Read(handleOfCounts));
        }
        counts = countsOfCircuits;
    }

    /// <summary>How many times each circuit was run.</summary>
    public long Shots { get; }

    /// <summary>
    /// Gives how many shots measured each value of the bits of a circuit, in the order of the values. A key
    /// has a character a bit, the first bit last.
    /// </summary>
    /// <param name="circuit">Which circuit of the job, from 0.</param>
    public IReadOnlyDictionary<string, long> GetCounts(int circuit = 0)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(circuit);
        ArgumentOutOfRangeException.ThrowIfGreaterThanOrEqual(circuit, counts.Count);
        return counts[circuit];
    }
}
