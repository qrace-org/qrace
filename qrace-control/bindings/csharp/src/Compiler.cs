// This code is part of rfqontrol.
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

using Rfqontrol.Generated;

namespace Rfqontrol;

/// <summary>Compiles OpenQASM 3 programs for Qblox clusters.</summary>
public static class Compiler
{
    /// <summary>
    /// Compiles a program for a chip and the clusters that are wired to it. What it gives is run with
    /// <see cref="Cluster.Run"/>.
    /// </summary>
    public static CompiledInstructions Compile(
        string program,
        DeviceConfig device,
        HardwareConfig hardware,
        CompileOptions? options = null)
    {
        Arguments.CheckText(program, nameof(program));
        ArgumentNullException.ThrowIfNull(device);
        ArgumentNullException.ThrowIfNull(hardware);
        options ??= new CompileOptions();
        var repetitions = Arguments.CheckCount(options.Repetitions, nameof(options.Repetitions));
        using var handle = RfqApi.ConversionOptionsNew();
        WriteOptions(handle, options);
        using var compiled = RfqApi.Compile(program, device.Handle, hardware.Handle, repetitions, handle);
        return new CompiledInstructions(compiled);
    }

    /// <summary>Copies options into the library.</summary>
    private static void WriteOptions(RfqConversionOptions handle, CompileOptions options)
    {
        foreach (var (name, input) in options.Inputs ?? new Dictionary<string, Input>())
        {
            ArgumentNullException.ThrowIfNull(input, name);
            input.AddTo(handle, Arguments.CheckText(name, nameof(options.Inputs)));
        }
        foreach (var (name, text) in options.Includes ?? new Dictionary<string, string>())
        {
            Arguments.CheckText(name, nameof(options.Includes));
            RfqApi.ConversionOptionsAddInclude(handle, name, Arguments.CheckText(text, nameof(options.Includes)));
        }
        if (options.TimeStep is double timeStep)
        {
            RfqApi.ConversionOptionsSetTimeStep(handle, timeStep);
        }
        if (options.MaxOperations is long maxOperations)
        {
            ArgumentOutOfRangeException.ThrowIfNegative(maxOperations, nameof(options.MaxOperations));
            RfqApi.ConversionOptionsSetMaxOperations(handle, (ulong)maxOperations);
        }
    }
}
