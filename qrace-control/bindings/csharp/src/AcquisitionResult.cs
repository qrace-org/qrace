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
using QraceControl.Generated;

namespace Qrace.Control;

/// <summary>
/// What one acquisition measured. Which of the records below it is says what its values are. A value nothing
/// was acquired for is NaN.
/// </summary>
public abstract record AcquisitionResult
{
    private protected AcquisitionResult(QraceControlAcquisitionResult result)
    {
        Protocol = (AcquisitionProtocol)result.Protocol;
        BinMode = (BinMode)result.BinMode;
        Repetitions = (int)result.Repetitions;
    }

    /// <summary>How the acquisition was made.</summary>
    public AcquisitionProtocol Protocol { get; }

    /// <summary>What repeating the program did to it.</summary>
    public BinMode BinMode { get; }

    /// <summary>How many repetitions the values hold: 1 if they were averaged into one.</summary>
    public int Repetitions { get; }

    /// <summary>The results as the library takes them.</summary>
    internal static QraceControlAcquisitionResult[] WriteAll(IReadOnlyDictionary<string, AcquisitionResult> results)
    {
        ArgumentNullException.ThrowIfNull(results);
        return [.. results.Select(labelled => labelled.Value.Write() with
        {
            Label = Arguments.CheckText(labelled.Key, nameof(results)),
            Protocol = (QraceControlAcquisitionProtocol)labelled.Value.Protocol,
            BinMode = (QraceControlBinMode)labelled.Value.BinMode,
            Repetitions = (uint)labelled.Value.Repetitions,
        })];
    }

    /// <summary>The values of this result, as the library takes them.</summary>
    private protected abstract QraceControlAcquisitionResult Write();

    /// <summary>Copies the results of a run out of the library, by label.</summary>
    internal static Dictionary<string, AcquisitionResult> ReadAll(QraceControlResults handle)
    {
        var results = new Dictionary<string, AcquisitionResult>();
        var count = QraceControlApi.ResultsGetCount(handle);
        for (nuint index = 0; index < count; index++)
        {
            var result = QraceControlApi.ResultsGet(handle, index);
            results.Add(result.Label!, Read(result));
        }
        return results;
    }

    /// <summary>Copies one result.</summary>
    internal static AcquisitionResult Read(QraceControlAcquisitionResult result)
    {
        return result.Kind switch
        {
            QraceControlValuesKind.Iq => new IqResult(result),
            QraceControlValuesKind.Thresholded => new ThresholdedResult(result),
            QraceControlValuesKind.Counts => new CountsResult(result),
            QraceControlValuesKind.Distribution => new DistributionResult(result),
            QraceControlValuesKind.Times => new TimesResult(result),
            QraceControlValuesKind.TimeTraces => new TimeTracesResult(result),
            _ => throw new InvalidOperationException($"The library gave values of no known kind: {result.Kind}."),
        };
    }
}

/// <summary>A 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged.</summary>
public sealed record ThresholdedResult : AcquisitionResult
{
    internal ThresholdedResult(QraceControlAcquisitionResult result)
        : base(result)
    {
        Values = result.Values;
    }

    /// <summary>The values, one repetition after the other.</summary>
    public IReadOnlyList<double> Values { get; }

    private protected override QraceControlAcquisitionResult Write()
    {
        return new QraceControlAcquisitionResult { Kind = QraceControlValuesKind.Thresholded, Values = [.. Values] };
    }
}

/// <summary>Points of the IQ plane.</summary>
public sealed record IqResult : AcquisitionResult
{
    internal IqResult(QraceControlAcquisitionResult result)
        : base(result)
    {
        Values = [.. result.Values.Zip(result.Imaginary, (real, imaginary) => new Complex(real, imaginary))];
    }

    /// <summary>The points, one repetition after the other.</summary>
    public IReadOnlyList<Complex> Values { get; }

    private protected override QraceControlAcquisitionResult Write()
    {
        return new QraceControlAcquisitionResult
        {
            Kind = QraceControlValuesKind.Iq,
            Values = [.. Values.Select(point => point.Real)],
            Imaginary = [.. Values.Select(point => point.Imaginary)],
        };
    }
}

/// <summary>Counts of triggers.</summary>
public sealed record CountsResult : AcquisitionResult
{
    internal CountsResult(QraceControlAcquisitionResult result)
        : base(result)
    {
        Values = result.Values;
    }

    /// <summary>The counts, one repetition after the other.</summary>
    public IReadOnlyList<double> Values { get; }

    private protected override QraceControlAcquisitionResult Write()
    {
        return new QraceControlAcquisitionResult { Kind = QraceControlValuesKind.Counts, Values = [.. Values] };
    }
}

/// <summary>How many repetitions had each count of triggers.</summary>
public sealed record DistributionResult : AcquisitionResult
{
    internal DistributionResult(QraceControlAcquisitionResult result)
        : base(result)
    {
        Counts = Array.ConvertAll(result.Counts, count => (int)count);
        Occurrences = Array.ConvertAll(result.Occurrences, occurrences => (int)occurrences);
    }

    /// <summary>Each count of triggers there was.</summary>
    public IReadOnlyList<int> Counts { get; }

    /// <summary>How many repetitions had each of them.</summary>
    public IReadOnlyList<int> Occurrences { get; }

    private protected override QraceControlAcquisitionResult Write()
    {
        return new QraceControlAcquisitionResult
        {
            Kind = QraceControlValuesKind.Distribution,
            Counts = [.. Counts.Select(count => (uint)count)],
            Occurrences = [.. Occurrences.Select(occurrences => (uint)occurrences)],
        };
    }
}

/// <summary>Times of triggers, in nanoseconds.</summary>
public sealed record TimesResult : AcquisitionResult
{
    internal TimesResult(QraceControlAcquisitionResult result)
        : base(result)
    {
        Values = result.Values;
    }

    /// <summary>The times, one repetition after the other.</summary>
    public IReadOnlyList<double> Values { get; }

    private protected override QraceControlAcquisitionResult Write()
    {
        return new QraceControlAcquisitionResult { Kind = QraceControlValuesKind.Times, Values = [.. Values] };
    }
}

/// <summary>The times of the triggers of each window, in nanoseconds.</summary>
public sealed record TimeTracesResult : AcquisitionResult
{
    internal TimeTracesResult(QraceControlAcquisitionResult result)
        : base(result)
    {
        Values = ReadTraces(result);
    }

    /// <summary>The times of each window.</summary>
    public IReadOnlyList<IReadOnlyList<double>> Values { get; }

    /// <summary>Cuts the times of all windows, which are one after the other, where each window ends.</summary>
    private static List<double[]> ReadTraces(QraceControlAcquisitionResult result)
    {
        var traces = new List<double[]>();
        var start = 0;
        foreach (var end in result.TraceEnds)
        {
            traces.Add(result.Values[start..(int)end]);
            start = (int)end;
        }
        return traces;
    }

    private protected override QraceControlAcquisitionResult Write()
    {
        var end = 0;
        return new QraceControlAcquisitionResult
        {
            Kind = QraceControlValuesKind.TimeTraces,
            Values = [.. Values.SelectMany(trace => trace)],
            TraceEnds = [.. Values.Select(trace => (nuint)(end += trace.Count))],
        };
    }
}
