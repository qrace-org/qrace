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

public class TwinValueTests
{
    [Fact]
    public void A_program_runs_on_a_twin_of_a_chip_and_a_wiring_made_of_values()
    {
        using var compiled = TwoQubits.Compile(TwoQubits.One, new CompileOptions { Repetitions = 5 });
        using var chip = MakeChip();
        using var wiring = MakeWiring();
        using var twin = Twin.Start(chip, wiring, new TwinOptions { Seed = 7 });
        using var cluster = Cluster.Connect(twin.ClusterAddress);

        var results = cluster.Run(compiled.Clusters["cluster"]);

        Assert.Equal(["spi"], twin.RackAddresses.Keys);
        Assert.Equal(5, Assert.IsType<ThresholdedResult>(results["c"]).Repetitions);
        Assert.Contains("\"c01\"", chip.ToJson());
    }

    [Fact]
    public void A_twin_of_two_clusters_listens_on_each()
    {
        var wiring = File.ReadAllText(TwoQubits.GetPath("wiring.toml"))
            .Replace("source = { component = \"cluster\"", "source = { component = \"readout\"")
            .Replace("sink = { component = \"cluster\"", "sink = { component = \"readout\"");
        var options = new TwinOptions
        {
            OtherClusters = new Dictionary<string, OtherCluster> { ["readout"] = new() },
        };

        using var chip = Chip.FromFile(TwoQubits.GetPath("chip.toml"));
        using var split = Wiring.FromToml("synq = [\"cluster\", \"readout\"]\n" + wiring);
        using var twin = Twin.Start(chip, split, options);

        using var drive = Cluster.Connect(twin.ClusterAddress);
        using var readout = Cluster.Connect(twin.OtherClusterAddresses["readout"]);
        Assert.DoesNotContain(4, drive.GetModules().Keys);
        Assert.Contains(4, readout.GetModules().Keys);
    }

    [Theory]
    [InlineData(300, 1)]
    [InlineData(-1, 1)]
    [InlineData(4, 300)]
    public void A_bias_line_at_no_module_or_DAC_is_refused(int module, int dac)
    {
        var lines = new WiringLines
        {
            Biases = new Dictionary<string, BiasLine> { ["c01"] = new("spi", module, dac) },
        };

        Assert.Throws<ArgumentOutOfRangeException>(() => Wiring.Create(lines));
    }

    private static Chip MakeChip()
    {
        var coupler = new Coupler(["q0", "q1"], 7e9, -100e6, [80e6, 80e6], 0.25)
        {
            T1 = 20e-6,
            T2 = 20e-6,
            FluxOffset = 0.2,
            FluxPerCurrent = 20,
        };
        return Chip.Create(
            new Dictionary<string, Transmon> { ["q0"] = MakeTransmon(4.8e9), ["q1"] = MakeTransmon(4.5e9) },
            new Dictionary<string, Resonator> { ["q0"] = MakeResonator(6.5e9), ["q1"] = MakeResonator(6.7e9) },
            new Dictionary<string, Coupler> { ["c01"] = coupler },
            noiseSeed: 7);
    }

    private static Transmon MakeTransmon(double frequency)
    {
        return new Transmon(frequency, -230e6, 25e6, 60e-6, 50e-6);
    }

    private static Resonator MakeResonator(double frequency)
    {
        return new Resonator(frequency, -1e6, frequency + 2e6, 0.5, 1e6, 2e4);
    }

    private static Wiring MakeWiring()
    {
        var feedline = new Feedline(["q0", "q1"], new("cluster", 4, 0, -20), new("cluster", 4, 0))
        {
            Noise = 1e-3,
            Delay = 100,
        };
        return Wiring.Create(new WiringLines
        {
            Drives = new Dictionary<string, Connector> { ["q0"] = new("cluster", 2, 0), ["q1"] = new("cluster", 2, 1) },
            Feedlines = [feedline],
            Fluxes = new Dictionary<string, FluxLine> { ["c01"] = new(new("cluster", 6, 0)) },
            Biases = new Dictionary<string, BiasLine> { ["c01"] = new("spi", 4, 1) },
        });
    }
}
