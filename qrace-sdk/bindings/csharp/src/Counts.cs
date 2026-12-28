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

using System.Collections.Immutable;
using Alqontrol.Generated;

namespace Alqontrol;

/// <summary>
/// What is done with counts: how many shots measured each value of the bits. A key has a character a bit,
/// the first bit last: a circuit that flips qubit 0 of two and measures both counts <c>01</c>.
/// </summary>
public static class Counts
{
    /// <summary>
    /// Counts what the bits of a circuit were at the end of each shot, where a device ran it. The circuit is
    /// the one that ran, as <see cref="Transpiler.Transpile"/> gave it.
    /// </summary>
    /// <param name="circuit">The circuit the device ran.</param>
    /// <param name="measured">
    /// What each bit was measured as, by its name, <c>c[0]</c>: a 0 or a 1 for every measurement into it, shot
    /// by shot, as rfqontrol gives it.
    /// </param>
    public static IReadOnlyDictionary<string, long> FromShots(
        QuantumCircuit circuit,
        IReadOnlyDictionary<string, double[]> measured)
    {
        ArgumentNullException.ThrowIfNull(circuit);
        ArgumentNullException.ThrowIfNull(measured);
        using var bits = AlqApi.MeasuredBitsNew();
        foreach (var (name, values) in measured)
        {
            if (values is null)
            {
                throw new ArgumentException($"The bit '{name}' has null in place of its values.", nameof(measured));
            }
            AlqApi.MeasuredBitsSet(bits, Arguments.CheckText(name, nameof(measured)), values);
        }
        using var counts = AlqApi.GetCountsOfShots(circuit.Handle, bits);
        return Read(counts);
    }

    /// <summary>
    /// Gives the mean of an observable over the shots that were counted. The observable is of <c>I</c> and
    /// <c>Z</c> only: a count says nothing of an X or a Y.
    /// </summary>
    public static double GetExpectationValue(IReadOnlyDictionary<string, long> counts, SparsePauliOp observable)
    {
        ArgumentNullException.ThrowIfNull(observable);
        using var handle = Write(counts);
        return AlqApi.GetExpectationValueOfCounts(handle, observable.Handle);
    }

    /// <summary>
    /// Draws counts as the text of an SVG chart: a bar for each key, as high as its count.
    /// </summary>
    public static string DrawHistogramSvg(IReadOnlyDictionary<string, long> counts, HistogramOptions? options = null)
    {
        using var handle = Write(counts);
        using var handleOfOptions = AlqApi.HistogramOptionsNew();
        if (options?.Scale is double scale)
        {
            AlqApi.HistogramOptionsSetScale(handleOfOptions, scale);
        }
        if (options?.Theme is Theme theme)
        {
            AlqApi.HistogramOptionsSetTheme(handleOfOptions, theme.ToNative());
        }
        return AlqApi.DrawHistogramSvg(handle, handleOfOptions)!;
    }

    /// <summary>Copies counts out of the library, in the order of their keys.</summary>
    internal static ImmutableSortedDictionary<string, long> Read(AlqCounts handle)
    {
        var counts = ImmutableSortedDictionary.CreateBuilder<string, long>(StringComparer.Ordinal);
        var keyCount = AlqApi.CountsGetCount(handle);
        for (nuint index = 0; index < keyCount; index++)
        {
            var entry = AlqApi.CountsGet(handle, index);
            counts.Add(entry.Key!, (long)entry.Count);
        }
        return counts.ToImmutable();
    }

    /// <summary>Copies counts into the library, for the caller to dispose of.</summary>
    private static AlqCounts Write(IReadOnlyDictionary<string, long> counts)
    {
        ArgumentNullException.ThrowIfNull(counts);
        var keys = new List<string>();
        var values = new List<ulong>();
        foreach (var (key, count) in counts)
        {
            if (count < 0)
            {
                var message = $"The count of '{key}' is a number from 0.";
                throw new ArgumentOutOfRangeException(nameof(counts), count, message);
            }
            keys.Add(Arguments.CheckText(key, nameof(counts)));
            values.Add((ulong)count);
        }
        return AlqApi.CountsFromList([.. keys], [.. values]);
    }
}
