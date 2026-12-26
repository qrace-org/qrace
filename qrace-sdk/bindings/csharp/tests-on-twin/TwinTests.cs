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

using System.Text.RegularExpressions;
using Alqontrol.Tests.Utils;
using Rfqontrol;

namespace Alqontrol.TestsOnTwin;

/// <summary>A circuit gives the same counts simulated and on rfqontrol's twin of a chip.</summary>
public class TwinTests
{
    private const int Shots = 500;

    /// <summary>The most shots that may differ: the gates and the readout are as good as a chip's.</summary>
    private const int MaxDifference = Shots / 10;

    private static readonly string Folder = Repository.GetPath("examples/twin");

    [Theory]
    [InlineData("h q[0]; cx q[0], q[1]; c = measure q;")]
    [InlineData("h q[0]; cx q[0], q[1]; h q; c = measure q;")]
    [InlineData("h q; x q[0]; cz q[0], q[1]; x q[0]; h q; x q; cz q[0], q[1]; x q; h q; c = measure q;")]
    [InlineData("h q[0]; c[0] = measure q[0]; if (c[0]) { x q[1]; } c[1] = measure q[1];")]
    public void A_circuit_is_counted_on_the_twin_as_it_is_simulated(string statements)
    {
        var program = $"include \"stdgates.inc\"; qubit[2] q; bit[2] c; {statements}";
        using var circuit = QuantumCircuit.FromQasm(program);

        var options = new SimulationOptions { Shots = Shots, Seed = 1 };
        var simulated = Simulator.Simulate(circuit, options).GetCounts();
        var measured = RunOnTwin(circuit);

        Assert.InRange(CountDifferingShots(simulated, measured), 0, MaxDifference);
    }

    [Fact]
    public void The_example_in_the_documentation_runs_as_it_is_written()
    {
        var page = File.ReadAllText(Repository.GetPath("docs/src/running-on-hardware.md"));
        var example = Regex.Match(page, "^```csharp\n(.*?)^```$", RegexOptions.Multiline | RegexOptions.Singleline);
        Environment.CurrentDirectory = Folder;

        var output = Programs.Run(Programs.Compile(example.Groups[1].Value));

        Assert.Contains("11: ", output);
    }

    /// <summary>Fits a circuit to the chip, runs it there, and counts what it measured.</summary>
    private static IReadOnlyDictionary<string, long> RunOnTwin(QuantumCircuit circuit)
    {
        using var target = Target.FromDeviceConfig(File.ReadAllText($"{Folder}/device.json"));
        using var fitted = Transpiler.Transpile(circuit, target).Circuit;

        using var device = DeviceConfig.FromFile($"{Folder}/device.json");
        using var hardware = HardwareConfig.FromFile($"{Folder}/hardware.json");
        var options = new CompileOptions { Repetitions = Shots };
        using var compiled = Compiler.Compile(fitted.ToQasm(), device, hardware, options);

        using var chip = Chip.FromFile($"{Folder}/chip.toml");
        using var wiring = Wiring.FromFile($"{Folder}/wiring.toml");
        using var twin = Twin.Start(chip, wiring, new TwinOptions { Seed = 7 });
        using var cluster = Cluster.Connect(twin.ClusterAddress);
        var results = cluster.Run(compiled.Clusters["cluster"], TimeSpan.FromMinutes(1));
        var bits = results.ToDictionary(bit => bit.Key, bit => ((ThresholdedResult)bit.Value).Values.ToArray());
        return Counts.FromShots(fitted, bits);
    }

    /// <summary>How many shots of one run would need another value for its counts to be the other's.</summary>
    private static long CountDifferingShots(
        IReadOnlyDictionary<string, long> counts,
        IReadOnlyDictionary<string, long> others)
    {
        return counts.Sum(count => Math.Max(0, count.Value - others.GetValueOrDefault(count.Key)));
    }
}
