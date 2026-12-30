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

using System.Numerics;
using Qrace.Generated;

namespace Qrace;

/// <summary>
/// What the circuits of a job measured. Its memory is given back when it is disposed of, or some time after
/// nothing uses it any more.
/// </summary>
public sealed class JobResult : IDisposable
{
    private readonly QraceJobResult handle;

    internal JobResult(QraceJobResult handle)
    {
        this.handle = handle;
    }

    /// <summary>How many times each circuit was run.</summary>
    public long Shots => (long)QraceApi.JobResultGetShots(Handle);

    /// <summary>How far the backend worked out what it measured.</summary>
    public MeasLevel MeasLevel => QraceApi.JobResultGetMeasLevel(Handle).ToMeasLevel();

    private QraceJobResult Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(handle.IsClosed, this);
            return handle;
        }
    }

    /// <summary>
    /// Gives how many shots measured each value of the bits of a circuit, in the order of the values, at
    /// <see cref="MeasLevel.Classified"/>. A key has a character a bit, the first bit last.
    /// </summary>
    /// <param name="circuit">Which circuit of the job, from 0.</param>
    public IReadOnlyDictionary<string, long> GetCounts(int circuit = 0)
    {
        using var counts = QraceApi.JobResultGetCounts(Handle, Arguments.CheckCount(circuit, nameof(circuit)));
        return Counts.Read(counts);
    }

    /// <summary>
    /// Gives the value of the bits of a circuit in each shot, in the order they were run, at
    /// <see cref="MeasLevel.Classified"/>.
    /// </summary>
    /// <param name="circuit">Which circuit of the job, from 0.</param>
    public string[] GetMemory(int circuit = 0)
    {
        return QraceApi.JobResultGetMemory(Handle, Arguments.CheckCount(circuit, nameof(circuit)))!.Split('\n');
    }

    /// <summary>
    /// Gives the points of each measured bit of a circuit, the lowest bit first, at
    /// <see cref="MeasLevel.Kerneled"/> and <see cref="MeasLevel.Raw"/>. A bit has a point for each shot, or
    /// only their mean; of a raw signal, one for each nanosecond.
    /// </summary>
    /// <param name="circuit">Which circuit of the job, from 0.</param>
    public Complex[][] GetPoints(int circuit = 0)
    {
        var index = Arguments.CheckCount(circuit, nameof(circuit));
        var pointsOfBits = new Complex[(int)QraceApi.JobResultGetMeasuredBitCount(Handle, index)][];
        for (var bit = 0; bit < pointsOfBits.Length; bit++)
        {
            pointsOfBits[bit] = QraceApi.JobResultGetPoints(Handle, index, (nuint)bit).ToComplex();
        }
        return pointsOfBits;
    }

    /// <summary>Gives the memory of the result back now.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }
}
