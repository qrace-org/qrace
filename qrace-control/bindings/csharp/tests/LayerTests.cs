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
using QraceControl.Generated;
using Qrace.Control.Tests.Utils;
using QraceTwin.Generated;

namespace Qrace.Control.Tests;

/// <summary>The generated layers, called as the package's own code calls them.</summary>
public class LayerTests
{
    private const string AbiPath = "crates/interface/c/abi.json";
    private const string ProgramPath = "crates/interface/rust/examples/data/program.qasm";
    private const string DevicePath = "tests/reference/devices/one_qubit.json";
    private const string ChipPath = "crates/twin/twin/tests/data/pair_chip.toml";
    private const string WiringPath = "crates/twin/twin/tests/data/pair_wiring.toml";
    private const QraceTwin.Generated.QraceControlFormat Toml = QraceTwin.Generated.QraceControlFormat.Toml;

    /// <summary>How long threads that should end are waited for, before the test says they never will.</summary>
    private static readonly TimeSpan Patience = TimeSpan.FromSeconds(60);

    /// <summary>A program whose third line has a character no program has, at column 3.</summary>
    private const string BrokenProgram = "qubit q;\n\n  ¤";

    [Fact]
    public void The_version_is_that_of_the_librarys_source()
    {
        using var abi = JsonDocument.Parse(Repository.ReadFile(AbiPath));
        Assert.Equal(QraceControlApi.Version, abi.RootElement.GetProperty("version").GetString());
    }

    [Fact]
    public void The_library_that_is_loaded_says_the_version_of_its_source()
    {
        Assert.Equal(QraceControlApi.Version, QraceControlApi.GetVersion());
        Assert.Equal(QraceTwinApi.Version, QraceTwinApi.GetVersion());
    }

    [Fact]
    public void A_syntax_error_is_an_exception_with_its_line_and_column()
    {
        var error = Assert.Throws<ControlException>(() => QraceControlApi.QasmParse(BrokenProgram));

        Assert.Equal(ErrorKind.InvalidInput, error.Kind);
        Assert.Equal((3, 3), (error.Line, error.Column));
        Assert.True(error.Message.Contains("line 3, column 3"), error.Message);
    }

    [Fact]
    public async Task An_error_is_read_on_the_thread_that_failed()
    {
        var programs = new[] { "¤", BrokenProgram };
        var places = new[] { (1, 1), (3, 3) };
        var rounds = programs.Select((program, index) => Task.Run(() =>
        {
            for (var round = 0; round < 200; round++)
            {
                var error = Assert.Throws<ControlException>(() => QraceControlApi.QasmParse(program));
                Assert.Equal(places[index], (error.Line, error.Column));
            }
        })).ToArray();

        await Task.WhenAll(rounds).WaitAsync(Patience, TestContext.Current.CancellationToken);
    }

    [Fact]
    public void A_handle_is_used_closed_early_and_refused_after()
    {
        var schedule = QraceControlApi.ConvertToSchedule(Repository.ReadFile(ProgramPath), null);
        var json = QraceControlApi.ScheduleToJson(schedule);
        Assert.True(json is not null && json.StartsWith('{'), json ?? "null");

        schedule.Dispose();
        schedule.Dispose();

        Assert.True(schedule.IsClosed, "the schedule is still open");
        Assert.Throws<ObjectDisposedException>(() => QraceControlApi.ScheduleToJson(schedule));
    }

    [Fact]
    public void A_handle_nobody_holds_is_let_go_of_for_the_collector_to_free()
    {
        var handles = MakeHandlesNobodyHolds();

        GC.Collect();
        GC.WaitForPendingFinalizers();
        GC.Collect();

        Assert.Equal(0, handles.Count(handle => handle.IsAlive));
    }

    /// <summary>Made in a method of their own, so that no local of the test still holds one.</summary>
    [MethodImpl(MethodImplOptions.NoInlining)]
    private static WeakReference[] MakeHandlesNobodyHolds()
    {
        var handles = new WeakReference[1000];
        for (var round = 0; round < handles.Length; round++)
        {
            handles[round] = new WeakReference(QraceControlApi.ConversionOptionsNew());
        }
        return handles;
    }

    [Fact]
    public void A_call_waits_for_a_handle_another_thread_is_using()
    {
        var program = "qubit q;\n" + string.Concat(Enumerable.Repeat("x q;\n", 1_000_000));
        using var options = QraceControlApi.ConversionOptionsNew();
        using var isInspecting = new ManualResetEventSlim();
        var clock = new Stopwatch();
        var inspected = TimeSpan.Zero;
        var inspecting = new Thread(() =>
        {
            clock.Start();
            isInspecting.Set();
            QraceControlApi.QasmInspect(program, options);
            inspected = clock.Elapsed;
        });

        inspecting.Start();
        isInspecting.Wait(TestContext.Current.CancellationToken);
        Thread.Sleep(50);
        QraceControlApi.ConversionOptionsAddInclude(options, "gates.inc", "gate h q { }");
        var changed = clock.Elapsed;
        inspecting.Join();

        // A busy computer may run either thread late: a change that did not wait is still made long before the end.
        Assert.True(changed > inspected / 2, "the options were changed while a call was reading them");
    }

    [Fact]
    public void A_call_does_not_wait_for_a_handle_that_several_may_read()
    {
        using var device = ReadDevice();
        using var uses = new QraceControl.Generated.HandleUses(device);

        var haveEnded = RunTogether(() => QraceControlApi.DeviceConfigToJson(device));

        Assert.True(haveEnded, "the call waits for the device");
    }

    [Fact]
    public void Calls_that_take_two_handles_in_opposite_orders_do_not_wait_for_each_other()
    {
        const int rounds = 100_000;
        using var device = ReadDevice();
        using var options = QraceControlApi.ConversionOptionsNew();

        var haveEnded = RunTogether(
            () => Repeat(rounds, () => QraceControlApi.ConversionOptionsSetDevice(options, device)),
            // Refused for want of a hardware configuration, once it holds the device and the options.
            () => Repeat(
                rounds,
                () => Assert.Throws<ControlException>(() => QraceControlApi.Compile("", device, null, 1, options))));

        Assert.True(haveEnded, "the two threads wait for each other");
    }

    [Fact]
    public void A_refused_call_lets_go_of_the_handles_it_took()
    {
        using var device = ReadDevice();
        using var options = QraceControlApi.ConversionOptionsNew();
        var closed = QraceControlApi.ConversionOptionsNew();
        closed.Dispose();

        Assert.Throws<ObjectDisposedException>(() => QraceControlApi.Compile("", device, null, 1, closed));
        var haveEnded = RunTogether(() => QraceControlApi.ConversionOptionsSetDevice(options, device));

        Assert.True(haveEnded, "the device is still held");
    }

    private static QraceControlDeviceConfig ReadDevice()
    {
        return QraceControlApi.DeviceConfigRead(Repository.ReadFile(DevicePath), QraceControl.Generated.QraceControlFormat.Json);
    }

    private static void Repeat(int rounds, Action run)
    {
        for (var round = 0; round < rounds; round++)
        {
            run();
        }
    }

    /// <summary>
    /// Runs each on a thread of its own, and says whether all have ended in time. One that has
    /// not is left behind: a background thread does not keep the program from ending.
    /// </summary>
    private static bool RunTogether(params Action[] runs)
    {
        var threads = runs.Select(run => new Thread(() => run()) { IsBackground = true }).ToArray();
        foreach (var thread in threads)
        {
            thread.Start();
        }
        return threads.All(thread => thread.Join(Patience));
    }

    [Fact]
    public void A_value_no_enum_has_is_refused()
    {
        var result = new QraceControlAcquisitionResult { Label = "c", Protocol = (QraceControlAcquisitionProtocol)99 };

        Assert.Throws<ArgumentOutOfRangeException>(() => QraceControlApi.ScheduleRead("{}", (QraceControl.Generated.QraceControlFormat)99));
        Assert.Throws<ArgumentOutOfRangeException>(() => QraceControlApi.QbloxJoinBits([result], "c"));
    }

    [Fact]
    public void Structs_cross_both_ways_with_their_arrays()
    {
        const string program =
            "qubit q; bit c; c = measure q; output int[8] sign; sign = 1 - 2 * int(c); "
            + "output array[bool, 2] flags; flags[0] = bool(c); flags[1] = true;";
        var result = new QraceControlAcquisitionResult
        {
            Label = "c",
            Protocol = QraceControlAcquisitionProtocol.ThresholdedIqIntegration,
            BinMode = QraceControlBinMode.Append,
            Repetitions = 2,
            Kind = QraceControlValuesKind.Thresholded,
            Values = [1.0, 0.0],
        };

        using var outputs = QraceControlApi.ComputeOutputs(program, null, [result], 2);
        Assert.Equal((nuint)2, QraceControlApi.OutputsGetCount(outputs));
        var flags = QraceControlApi.OutputsGet(outputs, 0);
        var sign = QraceControlApi.OutputsGet(outputs, 1);

        Assert.Equal("flags", flags.Name);
        Assert.Equal(QraceControlOutputType.Bool, flags.OutputType);
        Assert.Equal([2], flags.Shape);
        Assert.Equal([true, true, false, true], flags.Bools);
        Assert.Equal("sign", sign.Name);
        Assert.Equal(QraceControlOutputType.Int, sign.OutputType);
        Assert.Equal(8u, sign.Width);
        Assert.Equal([-1, 1], sign.Integers);
        Assert.Empty(sign.Bools);

        using var numbers = QraceControlApi.QbloxJoinBits([result], "c");
        Assert.Equal([1ul, 0ul], QraceControlApi.NumbersGet(numbers));
    }

    [Fact]
    public void Arrays_that_share_a_length_must_be_as_long_as_each_other()
    {
        using var stretched = QraceControlApi.OperationStretchDelay(1e-7, ["a", "b"], [0.5, 2.0]);

        Assert.True(!stretched.IsInvalid, "no operation was made");
        Assert.Throws<ArgumentException>(() => QraceControlApi.OperationStretchDelay(1e-7, ["a", "b"], [0.5]));
    }

    [Fact]
    public void Arrays_in_place_cross_both_ways_and_take_as_many_values_as_they_have_room_for()
    {
        using var chip = QraceTwinApi.ChipRead(Repository.ReadFile(ChipPath), Toml);
        var values = QraceTwinApi.ChipGetValues(chip);
        var coupler = values.Couplers[0];
        Assert.Equal(["q0", "q1"], coupler.Transmons);
        Assert.Equal([80e6, 80e6], coupler.Couplings);

        using var copy = QraceTwinApi.ChipNew(values);
        var copied = QraceTwinApi.ChipGetValues(copy).Couplers[0];
        Assert.Equal(coupler.Transmons, copied.Transmons);
        Assert.Equal(coupler.Couplings, copied.Couplings);

        var withOneCoupling = values with { Couplers = [coupler with { Couplings = [80e6] }] };
        Assert.Throws<ArgumentException>(() => QraceTwinApi.ChipNew(withOneCoupling));
    }

    [Fact]
    public void A_twin_is_started_and_its_rack_answers_with_several_results()
    {
        using var chip = QraceTwinApi.ChipRead(Repository.ReadFile(ChipPath), Toml);
        using var wiring = QraceTwinApi.WiringRead(Repository.ReadFile(WiringPath), Toml);
        using var running = QraceTwinApi.Start(chip, wiring, null);

        var addresses = QraceTwinApi.GetAddresses(running);
        Assert.True(addresses.Cluster is not null, "the twin's cluster has no address");
        Assert.Equal("spi", string.Join(",", addresses.Racks.Select(rack => rack.Name)));
        using var rack = QraceControlApi.SpiRackConnect(addresses.Racks[0].Address, 5000);
        var voltages = QraceControlApi.SpiRackGetBatteryVoltages(rack);
        QraceControlApi.SpiRackAddSpiModule(rack, 1, QraceControlSpiModuleType.S4g);
        var modules = QraceControlApi.SpiRackGetModules(rack).Modules;

        Assert.True(voltages.Positive > 0 && voltages.Negative < 0, voltages.ToString());
        Assert.Single(modules);
        Assert.Equal(((byte)1, QraceControlSpiModuleType.S4g), (modules[0].Address, modules[0].ModuleType));
    }

    [Fact]
    public void A_struct_is_passed_by_value()
    {
        var amplitude = new QraceControlComplex { Re = 0.4375, Im = -0.15625 };
        using var builder = QraceControlApi.ScheduleBuilderNew("pulse", 1);
        using var pulse = QraceControlApi.OperationSquarePulse(amplitude, 2e-8, "q0:mw", null, 0.0);
        QraceControlApi.ScheduleBuilderAdd(builder, pulse, null, []);
        using var schedule = QraceControlApi.ScheduleBuilderBuild(builder);

        var json = QraceControlApi.ScheduleToJson(schedule) ?? "";
        Assert.True(json.Contains("0.4375") && json.Contains("-0.15625"), json);
    }

    [Fact]
    public void The_twins_chip_is_made_of_values_and_read_back()
    {
        var transmon = new QraceTwinTransmon
        {
            Name = "q0",
            Frequency = 4.8e9,
            Anharmonicity = -230e6,
            RabiFrequency = 25e6,
            T1 = 60e-6,
            T2 = 50e-6,
            PhaseDirection = QraceTwinPhaseDirection.Ahead,
            ResidualPopulation = 0.02,
            FrequencyDrift = 1e3,
        };
        var resonator = new QraceTwinResonator
        {
            Name = "q0",
            Frequency = 6.5e9,
            DispersiveShift = -1e6,
            BareFrequency = 6.502e9,
            CriticalAmplitude = 0.5,
            InternalQuality = 1e6,
            CouplingQuality = 2e4,
        };
        var values = new QraceTwinChipValues { Transmons = [transmon], Resonators = [resonator] };

        using var chip = QraceTwinApi.ChipNew(values);
        var read = QraceTwinApi.ChipGetValues(chip);

        Assert.Equal(transmon, read.Transmons.Single());
        Assert.Equal(resonator, read.Resonators.Single());
        Assert.Empty(read.Couplers);
        Assert.Equal(true, read.StaticZz);
        Assert.Null(read.NoiseSeed);

        var slow = values with { Transmons = [transmon with { T2 = 1.0 }] };
        var error = Assert.Throws<ControlException>(() => QraceTwinApi.ChipNew(slow));
        Assert.Equal(ErrorKind.InvalidInput, error.Kind);
        Assert.True(error.Message.Contains("longer than twice its t1"), error.Message);
    }
}
