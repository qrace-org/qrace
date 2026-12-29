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

/// <summary>A waveform or a weight of a sequence: its samples and the index the program plays it by.</summary>
public sealed record Waveform(IReadOnlyList<double> Data, int? Index = null);

/// <summary>An acquisition of a sequence: how many bins it has and the index the program acquires it by.</summary>
public sealed record AcquisitionSpec(int NumBins, int? Index = null);

/// <summary>A Q1ASM program for one sequencer, with the waveforms, weights and acquisitions it uses.</summary>
public sealed class Sequence : IDisposable
{
    private Sequence(QraceControlSequence handle)
    {
        Handle = handle;
    }

    /// <summary>A sequence of a program and what it uses, each by its name.</summary>
    public Sequence(
        string program,
        IReadOnlyDictionary<string, Waveform>? waveforms = null,
        IReadOnlyDictionary<string, Waveform>? weights = null,
        IReadOnlyDictionary<string, AcquisitionSpec>? acquisitions = null)
    {
        Handle = QraceControlApi.SequenceNew(
            Arguments.CheckText(program, nameof(program)), Write(waveforms), Write(weights), Write(acquisitions));
    }

    internal QraceControlSequence Handle { get; }

    /// <summary>Reads one of the sequence files of qblox-instruments.</summary>
    public static Sequence FromFile(string path)
    {
        var (text, format) = Document.ReadFile(path);
        return new Sequence(QraceControlApi.SequenceRead(text, format));
    }

    /// <summary>Reads the text of a sequence file in JSON.</summary>
    public static Sequence FromJson(string text)
    {
        return new Sequence(QraceControlApi.SequenceRead(Arguments.CheckText(text, nameof(text)), QraceControlFormat.Json));
    }

    /// <summary>Gives the memory of the sequence back now.</summary>
    public void Dispose()
    {
        Handle.Dispose();
    }

    private static QraceControlWaveform[] Write(IReadOnlyDictionary<string, Waveform>? waveforms)
    {
        return [.. (waveforms ?? new Dictionary<string, Waveform>()).Select(named => new QraceControlWaveform
        {
            Name = Arguments.CheckText(named.Key, nameof(waveforms)),
            Data = [.. named.Value.Data],
            Index = CheckIndex(named.Value.Index),
        })];
    }

    private static QraceControlAcquisitionSpec[] Write(IReadOnlyDictionary<string, AcquisitionSpec>? acquisitions)
    {
        return [.. (acquisitions ?? new Dictionary<string, AcquisitionSpec>()).Select(named => new QraceControlAcquisitionSpec
        {
            Name = Arguments.CheckText(named.Key, nameof(acquisitions)),
            NumBins = Arguments.CheckCount(named.Value.NumBins, nameof(acquisitions)),
            Index = CheckIndex(named.Value.Index),
        })];
    }

    private static uint? CheckIndex(int? index)
    {
        return index is int given ? Arguments.CheckCount(given, nameof(index)) : null;
    }
}
