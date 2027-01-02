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
using System.Runtime.CompilerServices;
using System.Text.Json;
using Qrace.Tuner.Tests.Utils;

namespace Qrace.Tuner.Tests;

public class SessionTests
{
    private const string Resonator = "resonator_spectroscopy";
    private const string Qubit = "qubit_01_spectroscopy";
    private const string Rabi = "rabi_oscillations";

    /// <summary>Where no cluster listens.</summary>
    private const string Nowhere = "127.0.0.1:1";

    [Fact]
    public void A_qubit_is_tuned_and_each_node_is_told_as_it_starts_and_as_it_ends()
    {
        using var chip = new TwoTransmons();
        using var session = chip.OpenSession();
        var told = new List<(string, bool)>();

        var runs = session.Tune(Rabi, progress =>
        {
            Assert.Equal(["q06"], progress.Elements);
            told.Add((progress.Node, progress.Run is not null));
        });

        Assert.Equal([Resonator, Qubit, Rabi], GetNodes(runs));
        Assert.Equal(
            [(Resonator, false), (Resonator, true), (Qubit, false), (Qubit, true), (Rabi, false), (Rabi, true)], told);
        Assert.InRange(runs[1].Fits["q06"]["frequency"].Value, 4.799e9, 4.801e9);
        Assert.All(runs, run => Assert.Empty(run.Failures));
        using var state = session.GetDeviceState();
        using var json = JsonDocument.Parse(state.ToJson());
        var status = json.RootElement.GetProperty("cs").GetProperty("q06").GetProperty(Rabi);
        Assert.Equal("calibrated", status.GetString());
        Assert.Contains("defcal", session.GetDeviceFile(), StringComparison.Ordinal);
    }

    [Fact]
    public void What_a_node_measured_is_complex_with_a_value_for_each_point_of_its_axes()
    {
        using var chip = new TwoTransmons();
        using var session = chip.OpenSession();

        var dataset = session.RunNode(Resonator).Dataset;

        var variable = Assert.IsType<ComplexVariable>(dataset.Variables["yq06"]);
        Assert.Equal(variable.Shape.Aggregate((product, length) => product * length), variable.Values.Count);
        Assert.Equal(variable.Axes.Select(axis => dataset.Axes[axis].Values.Count), variable.Shape);
        Assert.Contains(variable.Values, value => value.Imaginary != 0);
    }

    [Fact]
    public void A_session_starts_from_what_an_earlier_one_found()
    {
        using var chip = new TwoTransmons();
        using var earlier = chip.OpenSession();
        earlier.Tune(Resonator);
        using var start = earlier.GetDeviceState();
        earlier.Dispose();

        using var session = Session.Open(chip.Options with { Start = start });

        Assert.Equal([Qubit], GetNodes(session.Tune(Qubit)));
    }

    [Fact]
    public void Nodes_run_in_the_order_given()
    {
        using var chip = new TwoTransmons();
        using var session = chip.OpenSession();

        string[] nodes = [Resonator, Qubit, Resonator];

        Assert.Equal(nodes, GetNodes(session.RunNodes(nodes)));
    }

    [Fact]
    public void A_node_runs_after_those_it_is_told_to()
    {
        using var chip = new TwoTransmons();
        var dependsOn = new Dictionary<string, IReadOnlyList<string>> { [Qubit] = [] };
        using var session = Session.Open(chip.Options with { DependsOn = dependsOn });

        Assert.Equal([Qubit], GetNodes(session.Tune(Qubit)));
    }

    [Fact]
    public void A_tune_is_stopped_by_the_function_it_tells_and_the_session_goes_on()
    {
        using var chip = new TwoTransmons();
        using var session = chip.OpenSession();

        var error = Assert.Throws<TunerException>(() => session.Tune(Rabi, _ => session.Stop()));

        Assert.Equal(ErrorKind.Stopped, error.Kind);
        Assert.Contains("q06", session.RunNode(Resonator).Fits);
    }

    [Fact]
    public async Task A_tune_is_stopped_from_another_thread()
    {
        using var chip = new TwoTransmons();
        using var session = chip.OpenSession();
        using var isStarted = new ManualResetEventSlim();
        var tuning = Task.Run(() => session.Tune(Rabi, _ => isStarted.Set()), TestContext.Current.CancellationToken);
        isStarted.Wait(TestContext.Current.CancellationToken);

        session.Stop();

        var error = await Assert.ThrowsAsync<TunerException>(() => tuning);
        Assert.Equal(ErrorKind.Stopped, error.Kind);
    }

    [Fact]
    public async Task A_node_of_couplers_that_runs_alone_is_stopped_at_once()
    {
        using var chip = new TwoTransmons();
        using var session = chip.OpenCouplerSession();
        session.Tune(Resonator);
        var running = Task.Run(
            () => session.RunNode("resonator_spectroscopy_vs_current"), TestContext.Current.CancellationToken);
        await Task.Delay(TimeSpan.FromSeconds(1), TestContext.Current.CancellationToken);

        var watch = Stopwatch.StartNew();
        session.Stop();
        var duration = watch.Elapsed;

        Assert.True(duration < TimeSpan.FromMilliseconds(100), $"Stop took {duration}");
        var error = await Assert.ThrowsAsync<TunerException>(() => running);
        Assert.Equal(ErrorKind.Stopped, error.Kind);
    }

    [Fact]
    public void What_the_function_a_tune_tells_throws_ends_the_tune()
    {
        using var chip = new TwoTransmons();
        using var session = chip.OpenSession();
        var enough = new TimeZoneNotFoundException("enough");

        var error = Assert.Throws<TimeZoneNotFoundException>(() => session.Tune(Rabi, _ => throw enough));

        Assert.Same(enough, error);
        Assert.Contains("q06", session.RunNode(Resonator).Fits);
    }

    [Fact]
    public void A_tune_that_is_left_early_has_run_its_node_in_hand()
    {
        using var output = new OutputFolder();
        using var chip = new TwoTransmons();
        using var session = Session.Open(chip.Options with { Output = output.Path });

        Assert.Throws<TimeZoneNotFoundException>(
            () => session.Tune(Rabi, _ => throw new TimeZoneNotFoundException()));

        Assert.Single(output.FindDatasets());
    }

    [Fact]
    public void A_call_from_the_function_a_tune_tells_is_refused_at_once()
    {
        using var chip = new TwoTransmons();
        using var session = chip.OpenSession();

        var runs = session.Tune(Resonator, _ =>
        {
            AssertInTune(() => session.RunNode(Resonator));
            AssertInTune(() => session.Tune(Resonator));
            AssertInTune(() => session.GetDeviceState());
        });

        Assert.Single(runs);
    }

    [Fact]
    public async Task Calls_of_two_threads_wait_for_each_other()
    {
        using var chip = new TwoTransmons();
        using var session = chip.OpenSession();

        var runs = await Task.WhenAll(
            Task.Run(() => session.RunNode(Resonator), TestContext.Current.CancellationToken),
            Task.Run(() => session.RunNode(Resonator), TestContext.Current.CancellationToken));

        Assert.All(runs, run => Assert.Contains("q06", run.Fits));
    }

    [Fact]
    public void A_node_that_is_not_known_is_refused_saying_so()
    {
        using var chip = new TwoTransmons();
        using var session = chip.OpenSession();

        var error = Assert.Throws<TunerException>(() => session.Tune("rabi"));

        Assert.Equal(ErrorKind.InvalidInput, error.Kind);
        Assert.Contains("rabi", error.Message, StringComparison.Ordinal);
    }

    [Fact]
    public void A_cluster_that_is_not_there_is_a_connection_error()
    {
        var error = Assert.Throws<TunerException>(() => Session.Open(TwoTransmons.GetOptions(Nowhere)));

        Assert.Equal(ErrorKind.Connection, error.Kind);
    }

    [Fact]
    public void A_tune_is_stopped_as_its_session_is_closed()
    {
        using var chip = new TwoTransmons();
        using var session = chip.OpenSession();
        var nodes = new HashSet<string>();

        var error = Assert.Throws<TunerException>(() => session.Tune(Rabi, progress =>
        {
            nodes.Add(progress.Node);
            session.Dispose();
        }));

        Assert.Equal(ErrorKind.Stopped, error.Kind);
        Assert.Equal([Resonator], nodes);
    }

    [Fact]
    public void A_closed_session_is_refused_and_closing_it_again_does_nothing()
    {
        using var chip = new TwoTransmons();
        var session = chip.OpenSession();
        session.Dispose();

        Assert.Throws<ObjectDisposedException>(() => session.RunNode(Resonator));
        Assert.Throws<ObjectDisposedException>(session.Stop);
        session.Dispose();
    }

    /// <summary>.NET closes a session once nothing holds it, and a session that is closed stops its tune.</summary>
    [Fact]
    public void A_session_that_nothing_else_holds_goes_through_its_tune()
    {
        using var chip = new TwoTransmons();

        var tuned = RunUnheldSession(chip, (session, onProgress) => session.Tune(Rabi, onProgress));
        var run = RunUnheldSession(chip, (session, onProgress) => session.RunNodes([Resonator, Qubit], onProgress));

        Assert.Equal([Resonator, Qubit, Rabi], GetNodes(tuned));
        Assert.Equal([Resonator, Qubit], GetNodes(run));
    }

    [Fact]
    public void An_argument_that_cannot_be_used_is_refused_by_its_name()
    {
        var options = TwoTransmons.GetOptions(Nowhere);

        AssertRefused("Qubits", options with { Qubits = null! });
        AssertRefused("Qubits", options with { Qubits = ["q\0"] });
        AssertRefused("DeviceConfig", options with { DeviceConfig = null! });
        AssertRefused("HardwareConfig", options with { HardwareConfig = null! });
        AssertRefused("Clusters", options with { Clusters = new Dictionary<string, string> { ["cluster0"] = null! } });
        AssertRefused("Couplers", options with { Couplers = null! });
        AssertRefused("Output", options with { Output = "\0" });
        AssertRefused("Timeout", options with { Timeout = TimeSpan.Zero });
        AssertRefused("Timeout", options with { Timeout = TimeSpan.MaxValue });
        AssertRefused("DependsOn", options with { DependsOn = null! });
    }

    [Fact]
    public void An_SPI_configuration_and_the_port_of_its_rack_are_refused_without_each_other()
    {
        using var spiConfig = SpiConfig.FromFile(TwoTransmons.GetPath("spi_config.toml"));
        var options = TwoTransmons.GetOptions(Nowhere);

        AssertRefused("SpiPort", options with { SpiConfig = spiConfig });
        AssertRefused("SpiConfig", options with { SpiPort = "socket://localhost:1" });
    }

    [Fact]
    public void A_program_and_a_current_beyond_a_limit_fail_before_they_are_played_or_set()
    {
        using var chip = new TwoTransmons();
        NodeRun RunLimited(string limit, string lower, string node)
        {
            var text = File.ReadAllText(TwoTransmons.GetPath("limits.toml"));
            using var limits = Limits.FromToml(text.Replace(limit, lower, StringComparison.Ordinal));
            using var session = chip.OpenCouplerSession(limits);
            return session.RunNode(node);
        }

        var within = RunLimited("readout = 1.0", "readout = 1.0", Resonator);
        var program = Assert.Throws<TunerException>(() => RunLimited("readout = 1.0", "readout = 0.01", Resonator));
        var current = Assert.Throws<TunerException>(
            () => RunLimited("max_current = 3e-3", "max_current = 1e-6", "resonator_spectroscopy_vs_current"));

        Assert.Empty(within.Failures);
        Assert.Equal(ErrorKind.InvalidInput, program.Kind);
        Assert.Contains("max_amplitude", program.Message, StringComparison.Ordinal);
        Assert.Equal(ErrorKind.InvalidInput, current.Kind);
        Assert.Contains("max_current", current.Message, StringComparison.Ordinal);
    }

    [Fact]
    public void A_cz_is_tuned_and_the_seed_file_of_the_backend_holds_it()
    {
        using var chip = new TwoTransmons();
        using var session = chip.OpenCouplerSession();

        var runs = session.Tune("cz_local_phases");

        Assert.Equal("cz_local_phases", runs[^1].Node);
        Assert.Empty(runs[^1].Failures);
        Assert.Contains("defcal cz", session.GetDeviceFile(), StringComparison.Ordinal);
        using var state = session.GetDeviceState();
        Assert.Matches("full_name = \"q06_q07\"[^[]*cz_pulse_duration_constant = ", state.ToCalibrationSeed());
    }

    /// <summary>
    /// Runs a session and collects garbage meanwhile. A method with a <c>using</c>, as a test has, would hold it.
    /// </summary>
    [MethodImpl(MethodImplOptions.NoInlining)]
    private static IReadOnlyList<NodeRun> RunUnheldSession(
        TwoTransmons chip, Func<Session, Action<Progress>, IReadOnlyList<NodeRun>> run)
    {
        return run(chip.OpenSession(), _ =>
        {
            GC.Collect();
            GC.WaitForPendingFinalizers();
        });
    }

    private static IEnumerable<string> GetNodes(IEnumerable<NodeRun> runs)
    {
        return runs.Select(run => run.Node);
    }

    private static void AssertInTune(Func<object> call)
    {
        var watch = Stopwatch.StartNew();
        var error = Assert.Throws<TunerException>(call);

        Assert.Equal(ErrorKind.InvalidInput, error.Kind);
        Assert.Contains("in a tune", error.Message, StringComparison.Ordinal);
        Assert.True(watch.Elapsed < TimeSpan.FromSeconds(1), $"it took {watch.Elapsed}");
    }

    private static void AssertRefused(string name, SessionOptions options)
    {
        var error = Assert.ThrowsAny<ArgumentException>(() => Session.Open(options));

        Assert.Equal(name, error.ParamName);
    }
}
