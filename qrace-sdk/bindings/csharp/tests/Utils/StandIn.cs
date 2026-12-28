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

using System.Diagnostics;

namespace Alqontrol.Tests.Utils;

/// <summary>
/// A stand-in for a server that knows quantum computers, <c>crates/remote/stand-in</c>, which runs until it
/// is disposed of.
/// </summary>
public sealed class StandIn : IDisposable
{
    private static readonly string[] Arguments =
        ["run", "--quiet", "--release", "--locked", "--package", "alqontrol-stand-in"];

    /// <summary>The private key of <c>lab</c>, a client that the stand-in knows.</summary>
    public static readonly string ClientKey = Repository.GetPath("crates/remote/stand-in/client_key.pem");

    private readonly Process process;

    public StandIn()
    {
        var start = new ProcessStartInfo("cargo", Arguments)
        {
            WorkingDirectory = Repository.GetPath(""),
            RedirectStandardInput = true,
            RedirectStandardOutput = true,
        };
        process = Process.Start(start)!;
        Url = process.StandardOutput.ReadLine()!;
    }

    public string Url { get; }

    public void Dispose()
    {
        // It stops when its input ends.
        process.StandardInput.Close();
        process.WaitForExit();
        process.Dispose();
    }
}
