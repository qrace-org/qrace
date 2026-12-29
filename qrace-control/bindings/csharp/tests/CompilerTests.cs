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

using Qrace.Control.Tests.Utils;

namespace Qrace.Control.Tests;

public class CompilerTests
{
    [Fact]
    public void A_program_is_compiled_for_each_cluster_it_runs_on()
    {
        using var compiled = TwoQubits.Compile(TwoQubits.One, new CompileOptions { Repetitions = 10 });

        Assert.Equal(["cluster"], compiled.Clusters.Keys);
        Assert.Empty(compiled.Generic);
    }

    [Fact]
    public void A_document_is_read_the_same_from_a_file_and_from_a_text()
    {
        using var device = DeviceConfig.FromFile(TwoQubits.GetPath("device.json"));
        using var sameDevice = DeviceConfig.FromJson(device.ToJson());
        using var hardware = HardwareConfig.FromFile(TwoQubits.GetPath("hardware.json"));
        using var sameHardware = HardwareConfig.FromYaml(hardware.ToJson());

        Assert.Equal(device.ToJson(), sameDevice.ToJson());
        Assert.Equal(hardware.ToJson(), sameHardware.ToJson());
        Assert.Throws<ArgumentException>(() => DeviceConfig.FromFile("device.txt"));
    }

    [Fact]
    public void A_file_with_a_zero_character_is_refused_and_not_read_up_to_it()
    {
        var path = Path.Combine(Path.GetTempPath(), Path.GetRandomFileName() + ".toml");
        File.WriteAllText(path, File.ReadAllText(TwoQubits.GetPath("chip.toml")) + "\n\0garbage");
        try
        {
            Assert.Throws<ArgumentException>(() => Chip.FromFile(path));
        }
        finally
        {
            File.Delete(path);
        }
    }

    [Fact]
    public void Instructions_are_read_back_from_the_JSON_they_are_written_as()
    {
        using var compiled = TwoQubits.Compile(TwoQubits.One);
        var instructions = compiled.Clusters["cluster"];

        using var read = ClusterInstructions.FromJson(instructions.ToJson());

        Assert.Equal(instructions.ToJson(), read.ToJson());
    }

    [Fact]
    public void An_input_is_a_number_a_truth_value_or_an_array()
    {
        var expected = CompileWithInput("int value", "value * 100ns", 3);
        int[] list = [1, 2];
        var table = new[,] { { 7.0, 1.0 }, { 2.0, 7.0 } };

        Assert.Equal(expected, CompileWithInput("int value", "value * 100ns", 3L));
        Assert.Equal(expected, CompileWithInput("float value", "value * 100ns", 3.0));
        Assert.Equal(expected, CompileWithInput("float value", "value * 100ns", 3));
        Assert.Equal(expected, CompileWithInput("duration value", "value", 3e-7));
        Assert.Equal(expected, CompileWithInput("bool value", "(1 + 2 * int(value)) * 100ns", true));
        Assert.Equal(expected, CompileWithInput("array[int, 2] value", "(value[0] + value[1]) * 100ns", list));
        Assert.Equal(
            expected,
            CompileWithInput("array[float, 2, 2] value", "(value[0, 1] + value[1, 0]) * 100ns", table));
    }

    [Fact]
    public void An_included_file_is_given_as_its_text()
    {
        var includes = new Dictionary<string, string>
        {
            ["mine.inc"] = "include \"stdgates.inc\"; gate flip a { x a; }",
        };

        using var compiled = TwoQubits.Compile(
            "include \"mine.inc\"; qubit q; flip q; bit c = measure q;",
            new CompileOptions { Includes = includes });

        using var written = TwoQubits.Compile("include \"stdgates.inc\"; qubit q; x q; bit c = measure q;");
        Assert.Equal(written.Clusters["cluster"].ToJson(), compiled.Clusters["cluster"].ToJson());
    }

    [Fact]
    public void Dt_is_as_long_as_it_is_told_to_be()
    {
        using var compiled = TwoQubits.Compile(
            "qubit q; delay[100dt] q; bit c = measure q;",
            new CompileOptions { TimeStep = 4e-9 });

        using var written = TwoQubits.Compile("qubit q; delay[400ns] q; bit c = measure q;");
        Assert.Equal(written.Clusters["cluster"].ToJson(), compiled.Clusters["cluster"].ToJson());
    }

    [Fact]
    public void A_mistake_in_a_program_is_an_exception_with_where_it_is()
    {
        var error = Assert.Throws<ControlException>(() => TwoQubits.Compile("qubit q;\n\n  ¤"));

        Assert.Equal(ErrorKind.InvalidInput, error.Kind);
        Assert.Equal((3, 3), (error.Line, error.Column));
    }

    [Fact]
    public void What_cannot_be_used_is_refused()
    {
        var tooMany = Assert.Throws<ControlException>(() => Compile(new CompileOptions { MaxOperations = 1 }));
        Assert.Equal(ErrorKind.Unsupported, tooMany.Kind);
        Assert.Throws<ArgumentOutOfRangeException>(() => Compile(new CompileOptions { Repetitions = -1 }));
        Assert.Throws<ArgumentOutOfRangeException>(() => Compile(new CompileOptions { MaxOperations = -1 }));
        string[] texts = ["1"];
        Assert.Throws<ArgumentException>(
            () => Compile(new CompileOptions { Inputs = new Dictionary<string, Input> { ["a"] = texts } }));
        Assert.Throws<ArgumentNullException>(
            () => Compile(new CompileOptions { Inputs = new Dictionary<string, Input> { ["a"] = null! } }));
        Assert.Throws<ArgumentException>(() => TwoQubits.Compile("qubit q;\0"));
        Assert.Throws<ArgumentNullException>(() => TwoQubits.Compile(null!));
    }

    private static void Compile(CompileOptions options)
    {
        TwoQubits.Compile(TwoQubits.One, options).Dispose();
    }

    /// <summary>Compiles a program that declares one input and waits for as long as it says.</summary>
    private static string CompileWithInput(string declaration, string delay, Input value)
    {
        using var compiled = TwoQubits.Compile(
            $"input {declaration}; qubit q; delay[{delay}] q; bit c = measure q;",
            new CompileOptions { Inputs = new Dictionary<string, Input> { ["value"] = value } });
        return compiled.Clusters["cluster"].ToJson();
    }
}
