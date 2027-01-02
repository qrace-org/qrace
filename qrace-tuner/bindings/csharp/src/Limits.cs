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

using QraceTuner.Generated;

namespace Qrace.Tuner;

/// <summary>How far a session may go. What is beyond a limit fails its node before it is played or set.</summary>
public sealed class Limits : IDisposable
{
    private Limits(QraceTunerLimits handle)
    {
        Handle = handle;
    }

    internal QraceTunerLimits Handle { get; }

    /// <summary>Reads a file by the end of its name: <c>.toml</c> or <c>.json</c>.</summary>
    public static Limits FromFile(string path)
    {
        var (text, format) = Document.ReadFile(path);
        return new Limits(QraceTunerApi.LimitsRead(text, format));
    }

    /// <summary>Reads the text of a JSON file.</summary>
    public static Limits FromJson(string text)
    {
        return Read(text, QraceControlFormat.Json);
    }

    /// <summary>Reads the text of a TOML file.</summary>
    public static Limits FromToml(string text)
    {
        return Read(text, QraceControlFormat.Toml);
    }

    /// <summary>Gives what was read as the text of JSON.</summary>
    public string ToJson()
    {
        return QraceTunerApi.LimitsToJson(Handle)!;
    }

    /// <summary>Gives the memory of the limits back now.</summary>
    public void Dispose()
    {
        Handle.Dispose();
    }

    private static Limits Read(string text, QraceControlFormat format)
    {
        return new Limits(QraceTunerApi.LimitsRead(Arguments.CheckText(text, nameof(text)), format));
    }
}
