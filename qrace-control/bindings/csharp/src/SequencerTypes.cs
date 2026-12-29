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

using QraceControl.Generated;

namespace Qrace.Control;

/// <summary>What a sequencer is doing.</summary>
public enum SequencerState
{
    /// <summary>Nothing.</summary>
    Idle = 0,

    /// <summary>Ready to start.</summary>
    Armed = 1,

    /// <summary>Its program runs.</summary>
    Running = 2,

    /// <summary>Its program has stopped, and it still plays or acquires.</summary>
    Q1Stopped = 3,

    /// <summary>Done.</summary>
    Stopped = 4,
}

/// <summary>How well a sequencer fares.</summary>
public enum SequencerHealth
{
    /// <summary>Nothing is wrong.</summary>
    Okay = 0,

    /// <summary>Something may be wrong.</summary>
    Warning = 1,

    /// <summary>Something is wrong.</summary>
    Error = 2,
}

/// <summary>A setting of a module that is one number.</summary>
public enum ModuleParameter
{
    /// <summary>In decibels.</summary>
    OutputAttenuation = 1,

    /// <summary>In decibels.</summary>
    InputAttenuation = 2,

    /// <summary>In decibels.</summary>
    InputGain = 3,

    /// <summary>In volts.</summary>
    DacOffset = 4,

    /// <summary>In volts.</summary>
    OutputAmplifierOffset = 5,

    /// <summary>In volts.</summary>
    InputOffset = 6,

    /// <summary>In hertz.</summary>
    LoFrequency = 7,

    /// <summary>0 or 1.</summary>
    LoEnabled = 8,
}

/// <summary>How a sequencer is.</summary>
public sealed record SequencerStatus
{
    internal SequencerStatus(QraceControlSequencerStatus status)
    {
        Health = (SequencerHealth)status.Status;
        State = (SequencerState)status.State;
        ExitCode = status.ExitCode;
        InfoFlags = [.. status.InfoFlags.Select(flag => flag!)];
        WarnFlags = [.. status.WarnFlags.Select(flag => flag!)];
        ErrFlags = [.. status.ErrFlags.Select(flag => flag!)];
        Log = status.Log;
    }

    /// <summary>How well it fares.</summary>
    public SequencerHealth Health { get; }

    /// <summary>What it is doing.</summary>
    public SequencerState State { get; }

    /// <summary>What its program stopped with.</summary>
    public int ExitCode { get; }

    /// <summary>What it says of itself.</summary>
    public IReadOnlyList<string> InfoFlags { get; }

    /// <summary>What it warns of.</summary>
    public IReadOnlyList<string> WarnFlags { get; }

    /// <summary>What went wrong.</summary>
    public IReadOnlyList<string> ErrFlags { get; }

    /// <summary>What it logged, if it did.</summary>
    public string? Log { get; }
}

/// <summary>The trace of one input of a sequencer.</summary>
/// <param name="Data">The samples, one a nanosecond.</param>
/// <param name="IsOutOfRange">Whether the input was out of range.</param>
/// <param name="AvgCnt">How many traces were averaged.</param>
public sealed record ScopePath(IReadOnlyList<double> Data, bool IsOutOfRange, int AvgCnt);

/// <summary>The integrated bins of an acquisition.</summary>
/// <param name="Path0">The value of each bin on path 0, NaN where nothing was acquired.</param>
/// <param name="Path1">The value of each bin on path 1.</param>
/// <param name="Threshold">The thresholded value of each bin.</param>
/// <param name="AvgCnt">How many times each bin was acquired.</param>
public sealed record IntegratedBins(
    IReadOnlyList<double> Path0,
    IReadOnlyList<double> Path1,
    IReadOnlyList<double> Threshold,
    IReadOnlyList<int> AvgCnt);

/// <summary>What a sequencer acquired under one name.</summary>
/// <param name="Index">The index the program acquires it by.</param>
/// <param name="ScopePath0">The trace of path 0.</param>
/// <param name="ScopePath1">The trace of path 1.</param>
/// <param name="Bins">The integrated bins.</param>
public sealed record SequencerAcquisition(int Index, ScopePath ScopePath0, ScopePath ScopePath1, IntegratedBins Bins);

/// <summary>The outputs or inputs that each path of a sequencer is connected to.</summary>
/// <param name="Path0">Those of path 0.</param>
/// <param name="Path1">Those of path 1.</param>
public sealed record ChannelMap(IReadOnlyList<int> Path0, IReadOnlyList<int> Path1);
