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

/// <summary>A schedule of gates and pulse-level operations, as qblox-scheduler writes one.</summary>
public sealed class Schedule : IDisposable
{
    internal Schedule(QraceControlSchedule handle)
    {
        Handle = handle;
    }

    internal QraceControlSchedule Handle { get; }

    /// <summary>Reads a file by the end of its name: <c>.json</c>, <c>.yaml</c> or <c>.yml</c>.</summary>
    public static Schedule FromFile(string path)
    {
        var (text, format) = Document.ReadFile(path);
        return new Schedule(QraceControlApi.ScheduleRead(text, format));
    }

    /// <summary>Reads the text of a JSON file.</summary>
    public static Schedule FromJson(string text)
    {
        return new Schedule(QraceControlApi.ScheduleRead(Arguments.CheckText(text, nameof(text)), QraceControlFormat.Json));
    }

    /// <summary>A copy that is run <paramref name="repetitions"/> times, at least once.</summary>
    public Schedule WithRepetitions(int repetitions)
    {
        var count = Arguments.CheckCount(repetitions, nameof(repetitions));
        return new Schedule(QraceControlApi.ScheduleWithRepetitions(Handle, count));
    }

    /// <summary>Gives the schedule as the text of JSON.</summary>
    public string ToJson()
    {
        return QraceControlApi.ScheduleToJson(Handle)!;
    }

    /// <summary>Gives the memory of the schedule back now.</summary>
    public void Dispose()
    {
        Handle.Dispose();
    }
}
