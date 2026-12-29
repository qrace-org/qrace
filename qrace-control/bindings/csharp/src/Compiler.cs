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
        using var handle = QraceControlApi.ConversionOptionsNew();
        WriteOptions(handle, options);
        using var compiled = QraceControlApi.Compile(program, device.Handle, hardware.Handle, repetitions, handle);
        return new CompiledInstructions(compiled);
    }

    /// <summary>
    /// Converts an OpenQASM 3 program to a schedule of gates, run as many times as the options say, which
    /// <see cref="CompileToDevice"/> takes. A <c>durationof</c> or a <c>stretch</c> of gates needs the device.
    /// </summary>
    public static Schedule ConvertToSchedule(
        string program,
        CompileOptions? options = null,
        DeviceConfig? device = null)
    {
        Arguments.CheckText(program, nameof(program));
        options ??= new CompileOptions();
        using var handle = QraceControlApi.ConversionOptionsNew();
        WriteOptions(handle, options);
        if (device is not null)
        {
            QraceControlApi.ConversionOptionsSetDevice(handle, device.Handle);
        }
        using var converted = new Schedule(QraceControlApi.ConvertToSchedule(program, handle));
        return converted.WithRepetitions(options.Repetitions);
    }

    /// <summary>
    /// Reads what a program, and the files it includes, declare, without converting it. Registers of any size are
    /// reported, and what a conversion would refuse is not looked for.
    /// </summary>
    public static ProgramSummary InspectProgram(string program, IReadOnlyDictionary<string, string>? includes = null)
    {
        Arguments.CheckText(program, nameof(program));
        using var handle = QraceControlApi.ConversionOptionsNew();
        WriteOptions(handle, new CompileOptions { Includes = includes });
        return ProgramSummary.FromJson(QraceControlApi.QasmInspect(program, handle)!);
    }

    /// <summary>Compiles a schedule to the pulses of a device, each at its time.</summary>
    public static TimedSchedule CompileToDevice(Schedule schedule, DeviceConfig device)
    {
        ArgumentNullException.ThrowIfNull(schedule);
        ArgumentNullException.ThrowIfNull(device);
        return new TimedSchedule(QraceControlApi.CompileToDevice(schedule.Handle, device.Handle));
    }

    /// <summary>Compiles a timed schedule for the clusters. What it gives is run with <see cref="Cluster.Run"/>.</summary>
    public static CompiledInstructions CompileTimedSchedule(TimedSchedule schedule, HardwareConfig hardware)
    {
        ArgumentNullException.ThrowIfNull(schedule);
        ArgumentNullException.ThrowIfNull(hardware);
        using var compiled = QraceControlApi.QbloxCompile(schedule.Handle, hardware.Handle);
        return new CompiledInstructions(compiled);
    }

    /// <summary>
    /// Works out the <c>output</c> variables of a program from the results of a run of it, and gives each by its
    /// name. The repetitions, options and device are those the program was compiled with.
    /// </summary>
    public static IReadOnlyDictionary<string, Output> ComputeOutputs(
        string program,
        IReadOnlyDictionary<string, AcquisitionResult> results,
        int repetitions,
        CompileOptions? options = null,
        DeviceConfig? device = null)
    {
        Arguments.CheckText(program, nameof(program));
        using var handle = QraceControlApi.ConversionOptionsNew();
        WriteOptions(handle, options ?? new CompileOptions());
        if (device is not null)
        {
            QraceControlApi.ConversionOptionsSetDevice(handle, device.Handle);
        }
        var count = Arguments.CheckCount(repetitions, nameof(repetitions));
        using var outputs = QraceControlApi.ComputeOutputs(program, handle, AcquisitionResult.WriteAll(results), count);
        return Output.ReadAll(outputs);
    }

    /// <summary>
    /// Joins the bits of a register of the results into one number for each repetition: bit <c>k</c> of it is what
    /// <c>register[k]</c> was measured as.
    /// </summary>
    public static IReadOnlyList<ulong> JoinBits(
        IReadOnlyDictionary<string, AcquisitionResult> results,
        string register)
    {
        Arguments.CheckText(register, nameof(register));
        using var numbers = QraceControlApi.QbloxJoinBits(AcquisitionResult.WriteAll(results), register);
        return QraceControlApi.NumbersGet(numbers);
    }

    /// <summary>Copies options into the library.</summary>
    private static void WriteOptions(QraceControlConversionOptions handle, CompileOptions options)
    {
        foreach (var (name, input) in options.Inputs ?? new Dictionary<string, Input>())
        {
            ArgumentNullException.ThrowIfNull(input, name);
            input.AddTo(handle, Arguments.CheckText(name, nameof(options.Inputs)));
        }
        foreach (var (name, text) in options.Includes ?? new Dictionary<string, string>())
        {
            Arguments.CheckText(name, nameof(options.Includes));
            QraceControlApi.ConversionOptionsAddInclude(handle, name, Arguments.CheckText(text, nameof(options.Includes)));
        }
        if (options.TimeStep is double timeStep)
        {
            QraceControlApi.ConversionOptionsSetTimeStep(handle, timeStep);
        }
        if (options.LoopStrategy is LoopStrategy loopStrategy)
        {
            QraceControlApi.ConversionOptionsSetLoopStrategy(handle, (uint)loopStrategy);
        }
        if (options.MaxOperations is long maxOperations)
        {
            ArgumentOutOfRangeException.ThrowIfNegative(maxOperations, nameof(options.MaxOperations));
            QraceControlApi.ConversionOptionsSetMaxOperations(handle, (ulong)maxOperations);
        }
    }
}
