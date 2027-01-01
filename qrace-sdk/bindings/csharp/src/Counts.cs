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

using System.Collections.Immutable;
using Qrace.Generated;

namespace Qrace;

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
    /// by shot, as qrace-control gives it.
    /// </param>
    public static IReadOnlyDictionary<string, long> FromShots(
        QuantumCircuit circuit,
        IReadOnlyDictionary<string, double[]> measured)
    {
        ArgumentNullException.ThrowIfNull(circuit);
        ArgumentNullException.ThrowIfNull(measured);
        using var bits = QraceApi.MeasuredBitsNew();
        foreach (var (name, values) in measured)
        {
            if (values is null)
            {
                throw new ArgumentException($"The bit '{name}' has null in place of its values.", nameof(measured));
            }
            QraceApi.MeasuredBitsSet(bits, Arguments.CheckText(name, nameof(measured)), values);
        }
        using var counts = QraceApi.GetCountsOfShots(circuit.Handle, bits);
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
        return QraceApi.GetExpectationValueOfCounts(handle, observable.Handle);
    }

    /// <summary>
    /// Draws counts as the text of an SVG chart: a bar for each key, as high as its count.
    /// </summary>
    public static string DrawHistogramSvg(IReadOnlyDictionary<string, long> counts, HistogramOptions? options = null)
    {
        using var handle = Write(counts);
        using var handleOfOptions = Write(options);
        return QraceApi.DrawHistogramSvg(handle, handleOfOptions)!;
    }

    /// <summary>
    /// Draws the counts of 1 to 4 runs as one SVG chart, to compare them: each key has a bar of each run.
    /// </summary>
    public static string DrawHistogramOfRunsSvg(IReadOnlyList<NamedCounts> runs, HistogramOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(runs);
        using var handle = QraceApi.HistogramRunsNew();
        foreach (var run in runs)
        {
            using var counts = Write(run.Counts);
            QraceApi.HistogramRunsAdd(handle, Arguments.CheckText(run.Name, nameof(runs)), counts);
        }
        using var handleOfOptions = Write(options);
        return QraceApi.DrawHistogramOfRunsSvg(handle, handleOfOptions)!;
    }

    /// <summary>Copies counts out of the library, in the order of their keys.</summary>
    internal static ImmutableSortedDictionary<string, long> Read(QraceCounts handle)
    {
        var counts = ImmutableSortedDictionary.CreateBuilder<string, long>(StringComparer.Ordinal);
        var keyCount = QraceApi.CountsGetCount(handle);
        for (nuint index = 0; index < keyCount; index++)
        {
            var entry = QraceApi.CountsGet(handle, index);
            counts.Add(entry.Key!, (long)entry.Count);
        }
        return counts.ToImmutable();
    }

    /// <summary>Copies counts into the library, for the caller to dispose of.</summary>
    private static QraceCounts Write(IReadOnlyDictionary<string, long> counts)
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
        return QraceApi.CountsFromList([.. keys], [.. values]);
    }

    /// <summary>Copies options into the library, for the caller to dispose of.</summary>
    private static QraceHistogramOptions Write(HistogramOptions? options)
    {
        var handle = QraceApi.HistogramOptionsNew();
        try
        {
            if (options?.Scale is double scale)
            {
                QraceApi.HistogramOptionsSetScale(handle, scale);
            }
            if (options?.Theme is Theme theme)
            {
                QraceApi.HistogramOptionsSetTheme(handle, theme.ToNative());
            }
            if (options?.ShouldShowProbabilities is bool shouldShowProbabilities)
            {
                QraceApi.HistogramOptionsSetShouldShowProbabilities(handle, shouldShowProbabilities);
            }
            return handle;
        }
        catch
        {
            handle.Dispose();
            throw;
        }
    }
}
