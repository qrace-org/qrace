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

/// <summary>
/// What one cluster does to run a program: its settings, and what each of its sequencers plays.
/// </summary>
public sealed class ClusterInstructions : IDisposable
{
    internal ClusterInstructions(QraceControlClusterInstructions handle)
    {
        Handle = handle;
    }

    internal QraceControlClusterInstructions Handle { get; }

    /// <summary>Reads what <see cref="ToJson"/> gave, as in another process than compiled it.</summary>
    public static ClusterInstructions FromJson(string text)
    {
        var json = Arguments.CheckText(text, nameof(text));
        return new ClusterInstructions(QraceControlApi.ClusterInstructionsRead(json, QraceControlFormat.Json));
    }

    /// <summary>Gives the instructions as the text of JSON.</summary>
    public string ToJson()
    {
        return QraceControlApi.ClusterInstructionsToJson(Handle)!;
    }

    /// <summary>Gives the memory of the instructions back now.</summary>
    public void Dispose()
    {
        Handle.Dispose();
    }
}
