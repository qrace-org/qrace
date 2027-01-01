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

public class ClusterTests
{
    /// <summary>A pulse that is read as a point of the IQ plane.</summary>
    private const string ReadPoint = """
        OPENQASM 3;
        defcalgrammar "openpulse";
        bit point;
        cal {
          port q0_res;
          frame q0_ro = newframe(q0_res, 6.4995e9, 0.0);
          @qrace.clock q0.ro
          frame q0_acquire = newframe(q0_res, 6.4995e9, 0.0);
          play(q0_ro, constant(0.05, 1200ns));
          delay[100ns] q0_acquire;
          point = capture_v1(q0_acquire, 1us);
        }
        """;

    [Fact]
    public void A_cluster_says_what_it_is_and_has()
    {
        using var twin = TwoQubits.StartTwin();
        using var cluster = Cluster.Connect(twin.ClusterAddress);

        var modules = cluster.GetModules();

        Assert.Equal("Qblox", cluster.GetIdentity().Manufacturer);
        Assert.Equal([2, 4, 6], modules.Keys);
        Assert.Equal(new ClusterModule(4, "cluster_qrm", IsRf: true), modules[4]);
    }

    [Fact]
    public void A_program_runs_from_its_start_to_its_bits()
    {
        var results = RunOnTwin(TwoQubits.One, 50);

        var (label, result) = Assert.Single(results);
        var bits = Assert.IsType<ThresholdedResult>(result);
        Assert.Equal("c", label);
        Assert.Equal(AcquisitionProtocol.ThresholdedIqIntegration, bits.Protocol);
        Assert.Equal(BinMode.Append, bits.BinMode);
        Assert.Equal(50, bits.Repetitions);
        Assert.Equal(Enumerable.Repeat(1.0, 50), bits.Values);
    }

    [Fact]
    public async Task A_run_is_stopped_while_it_is_waited_for()
    {
        using var compiled = TwoQubits.Compile(TwoQubits.One);
        var instructions = compiled.Clusters["cluster"];
        using var twin = TwoQubits.StartTwin();
        using var cluster = Cluster.Connect(twin.ClusterAddress);
        cluster.Prepare(instructions);
        cluster.Arm(instructions);
        // It runs until the sequencer that it synchronizes with, which is not started.
        cluster.StartSequencer(2, 0);
        var waiting = Task.Run(() => cluster.WaitDone(instructions), TestContext.Current.CancellationToken);
        await Task.Delay(50, TestContext.Current.CancellationToken);

        cluster.StopRun();

        var error = await Assert.ThrowsAsync<ControlException>(() => waiting);
        Assert.Equal(ErrorKind.Stopped, error.Kind);
        Assert.Single(cluster.Run(instructions));
    }

    [Fact]
    public void Two_entangled_qubits_measure_the_same_nearly_always()
    {
        var results = RunOnTwin(File.ReadAllText(TwoQubits.GetPath("bell.qasm")), 200);

        var first = Assert.IsType<ThresholdedResult>(results["c[0]"]).Values;
        var second = Assert.IsType<ThresholdedResult>(results["c[1]"]).Values;
        Assert.InRange(first.Count(bit => bit == 1), 60, 140);
        Assert.InRange(first.Zip(second).Count(bits => bits.First == bits.Second), 170, 200);
    }

    [Fact]
    public void A_point_of_the_IQ_plane_is_a_complex_number()
    {
        var results = RunOnTwin(ReadPoint, 4);

        var points = Assert.IsType<IqResult>(results["point"]).Values;
        Assert.Equal(4, points.Count);
        Assert.All(points, point => Assert.True(point.Magnitude > 0));
    }

    [Fact]
    public async Task Runs_asked_for_at_one_time_each_get_the_results_of_their_own_program()
    {
        var options = new CompileOptions { Repetitions = 20 };
        using var one = TwoQubits.Compile(TwoQubits.One, options);
        using var zero = TwoQubits.Compile(TwoQubits.One.Replace("x q;", ""), options);
        using var twin = TwoQubits.StartTwin();
        using var cluster = Cluster.Connect(twin.ClusterAddress);

        var programs = new[] { one, zero, one, zero, one, zero };
        var runs = programs.Select(program => Task.Run(() => cluster.Run(program.Clusters["cluster"])));
        var results = await Task.WhenAll(runs);

        foreach (var (program, measured) in programs.Zip(results))
        {
            var bits = Assert.IsType<ThresholdedResult>(measured["c"]).Values;
            // Now and then a qubit decays while it is read.
            Assert.Equal(program == one, bits.Average() > 0.5);
        }
    }

    [Fact]
    public void Twins_of_one_seed_measure_the_same()
    {
        var first = Assert.IsType<IqResult>(RunOnTwin(ReadPoint, 20)["point"]);
        var second = Assert.IsType<IqResult>(RunOnTwin(ReadPoint, 20)["point"]);

        Assert.Equal(first.Values, second.Values);
    }

    [Fact]
    public void A_slot_has_the_module_it_is_told_to()
    {
        var modules = new Dictionary<int, ModuleType> { [8] = ModuleType.Qtm };
        using var twin = TwoQubits.StartTwin(new TwinOptions { Modules = modules });
        using var cluster = Cluster.Connect(twin.ClusterAddress);

        Assert.Equal("cluster_qtm", cluster.GetModules()[8].Model);
    }

    [Fact]
    public void A_chip_and_its_wiring_are_read_from_TOML_and_written_as_JSON()
    {
        using var chip = Chip.FromToml(File.ReadAllText(TwoQubits.GetPath("chip.toml")));
        using var wiring = Wiring.FromToml(File.ReadAllText(TwoQubits.GetPath("wiring.toml")));

        Assert.Contains("\"transmons\"", chip.ToJson());
        Assert.Contains("\"drives\"", wiring.ToJson());
        Assert.Throws<ControlException>(() => Chip.FromToml("transmons = 3"));
    }

    [Fact]
    public void A_cluster_that_is_closed_or_not_there_is_refused()
    {
        var twin = TwoQubits.StartTwin();
        var cluster = Cluster.Connect(twin.ClusterAddress);
        cluster.Dispose();
        cluster.Dispose();
        Assert.Throws<ObjectDisposedException>(cluster.GetIdentity);

        twin.Dispose();
        twin.Dispose();
        var error = Assert.Throws<ControlException>(
            () => Cluster.Connect(twin.ClusterAddress, TimeSpan.FromSeconds(1)));
        Assert.Equal(ErrorKind.Connection, error.Kind);
    }

    [Fact]
    public void A_run_with_a_wrong_timeout_does_not_touch_the_cluster()
    {
        using var compiled = TwoQubits.Compile(TwoQubits.One);
        var instructions = compiled.Clusters["cluster"];
        using var twin = TwoQubits.StartTwin();
        using var cluster = Cluster.Connect(twin.ClusterAddress);

        Assert.Throws<ArgumentOutOfRangeException>(() => cluster.Run(instructions, TimeSpan.Zero));

        var error = Assert.Throws<ControlException>(() => cluster.GetResults(instructions));
        Assert.Contains("were the instructions prepared?", error.Message);
    }

    [Fact]
    public void What_cannot_be_used_is_refused()
    {
        foreach (var timeout in new[] { TimeSpan.Zero, TimeSpan.FromSeconds(-1), TimeSpan.MaxValue })
        {
            Assert.Throws<ArgumentOutOfRangeException>(() => Cluster.Connect("localhost:1", timeout));
        }
        Assert.Throws<ArgumentNullException>(() => Cluster.Connect(null!));
        Assert.Throws<ArgumentOutOfRangeException>(() => TwoQubits.StartTwin(new TwinOptions { Port = 70_000 }));
        Assert.Throws<ArgumentException>(() => TwoQubits.StartTwin(new TwinOptions { Cluster = "cluster\0b" }));
    }

    /// <summary>Runs a program on a twin of the test chip.</summary>
    private static IReadOnlyDictionary<string, AcquisitionResult> RunOnTwin(string program, int repetitions)
    {
        using var compiled = TwoQubits.Compile(program, new CompileOptions { Repetitions = repetitions });
        using var twin = TwoQubits.StartTwin(new TwinOptions { Seed = 7 });
        using var cluster = Cluster.Connect(twin.ClusterAddress);
        return cluster.Run(compiled.Clusters["cluster"]);
    }
}
