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

namespace Qrace.Control.Tests.Utils;

/// <summary>A chip of two transmons, with what goes with it.</summary>
internal static class TwoQubits
{
    /// <summary>Puts a qubit in 1 and reads it.</summary>
    internal const string One = """
        OPENQASM 3;
        include "stdgates.inc";
        qubit q;
        bit c;
        reset q;
        x q;
        c = measure q;
        """;

    private const string Folder = "crates/twin/twin/examples/data";

    internal static string GetPath(string file)
    {
        return Repository.GetPath($"{Folder}/{file}");
    }

    internal static CompiledInstructions Compile(string program, CompileOptions? options = null)
    {
        using var device = DeviceConfig.FromFile(GetPath("device.json"));
        using var hardware = HardwareConfig.FromFile(GetPath("hardware.json"));
        return Compiler.Compile(program, device, hardware, options);
    }

    internal static Twin StartTwin(TwinOptions? options = null)
    {
        using var chip = Chip.FromFile(GetPath("chip.toml"));
        using var wiring = Wiring.FromFile(GetPath("wiring.toml"));
        return Twin.Start(chip, wiring, options);
    }
}
