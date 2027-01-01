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

using System.Diagnostics;

namespace Qrace.Control.Tests.Utils;

/// <summary>
/// A <c>qrace-instruments-emulator</c> of the repository, which is killed when this is disposed of.
/// <c>scripts/build-libraries.sh</c> builds it.
/// </summary>
internal sealed class Emulator : IDisposable
{
    private readonly Process process;

    internal Emulator(params string[] arguments)
    {
        var target = Environment.GetEnvironmentVariable("CARGO_TARGET_DIR") ?? Repository.GetPath("target");
        var start = new ProcessStartInfo(Path.Combine(target, "release/qrace-instruments-emulator"), arguments)
        {
            RedirectStandardOutput = true,
        };
        process = Process.Start(start)!;
        var said = process.StandardOutput.ReadLineAsync();
        if (!said.Wait(TimeSpan.FromSeconds(5)) || said.Result is null)
        {
            Dispose();
            throw new InvalidOperationException("The emulator said nothing.");
        }
        Address = said.Result[(said.Result.LastIndexOf(' ') + 1)..];
    }

    /// <summary>Where it listens.</summary>
    internal string Address { get; } = "";

    public void Dispose()
    {
        process.Kill();
        process.Dispose();
    }
}
