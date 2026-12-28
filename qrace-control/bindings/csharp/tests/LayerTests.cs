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

using System.Runtime.CompilerServices;
using System.Text.Json;
using Rfqontrol.Generated;
using Rfqontrol.Tests.Utils;
using RfqontrolTwin.Generated;

namespace Rfqontrol.Tests;

/// <summary>The generated layers, called as the package's own code calls them.</summary>
public class LayerTests
{
    private const string AbiPath = "crates/interface/c/abi.json";
    private const string ProgramPath = "crates/interface/rust/examples/data/program.qasm";
    private const string DevicePath = "tests/reference/devices/one_qubit.json";
    private const string ChipPath = "crates/twin/twin/tests/data/pair_chip.toml";
    private const string WiringPath = "crates/twin/twin/tests/data/pair_wiring.toml";
    private const RfqontrolTwin.Generated.RfqFormat Toml = RfqontrolTwin.Generated.RfqFormat.Toml;

    /// <summary>How long threads that should end are waited for, before the test says they never will.</summary>
    private static readonly TimeSpan Patience = TimeSpan.FromSeconds(60);

    /// <summary>A program whose third line has a character no program has, at column 3.</summary>
    private const string BrokenProgram = "qubit q;\n\n  ¤";

    [Fact]
    public void The_version_is_that_of_the_librarys_source()
    {
        using var abi = JsonDocument.Parse(Repository.ReadFile(AbiPath));
        Assert.Equal(RfqApi.Version, abi.RootElement.GetProperty("version").GetString());
    }

    [Fact]
    public void The_library_that_is_loaded_says_the_version_of_its_source()
    {
        Assert.Equal(RfqApi.Version, RfqApi.GetVersion());
        Assert.Equal(RfqTwinApi.Version, RfqTwinApi.GetVersion());
    }

    [Fact]
    public void A_syntax_error_is_an_exception_with_its_line_and_column()
    {
        var error = Assert.Throws<RfqontrolException>(() => RfqApi.QasmParse(BrokenProgram));

        Assert.Equal(ErrorKind.InvalidInput, error.Kind);
        Assert.Equal((3, 3), (error.Line, error.Column));
        Assert.True(error.Message.Contains("line 3, column 3"), error.Message);
    }

    [Fact]
    public void An_error_is_read_on_the_thread_that_failed()
    {
        var programs = new[] { "¤", BrokenProgram };
        var places = new[] { (1, 1), (3, 3) };
        var misplaced = new int[2];
        var threads = programs.Select((program, index) => new Thread(() =>
        {
            for (var round = 0; round < 200; round++)
            {
                var error = Assert.Throws<RfqontrolException>(() => RfqApi.QasmParse(program));
                if ((error.Line, error.Column) != places[index])
                {
                    misplaced[index]++;
                }
            }
        })).ToArray();
        foreach (var thread in threads)
        {
            thread.Start();
        }
        foreach (var thread in threads)
        {
            thread.Join();
        }

        Assert.Equal((0, 0), (misplaced[0], misplaced[1]));
    }

    [Fact]
    public void A_handle_is_used_closed_early_and_refused_after()
    {
        var schedule = RfqApi.ConvertToSchedule(Repository.ReadFile(ProgramPath), null);
        var json = RfqApi.ScheduleToJson(schedule);
        Assert.True(json is not null && json.StartsWith('{'), json ?? "null");

        schedule.Dispose();
        schedule.Dispose();

        Assert.True(schedule.IsClosed, "the schedule is still open");
        Assert.Throws<ObjectDisposedException>(() => RfqApi.ScheduleToJson(schedule));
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
            handles[round] = new WeakReference(RfqApi.ConversionOptionsNew());
        }
        return handles;
    }

    [Fact]
    public void A_call_waits_for_a_handle_another_thread_is_using()
    {
        var program = "qubit q;\n" + string.Concat(Enumerable.Repeat("x q;\n", 1_000_000));
        using var options = RfqApi.ConversionOptionsNew();
        var isInspected = false;
        var inspecting = new Thread(() =>
        {
            RfqApi.QasmInspect(program, options);
            Volatile.Write(ref isInspected, true);
        });

        inspecting.Start();
        Thread.Sleep(50);
        RfqApi.ConversionOptionsAddInclude(options, "gates.inc", "gate h q { }");
        // The other thread says that it is done a moment after it lets go of the options.
        inspecting.Join(50);
        var wasInspected = Volatile.Read(ref isInspected);
        inspecting.Join();

        Assert.True(wasInspected, "the options were changed while a call was reading them");
    }

    [Fact]
    public void A_call_does_not_wait_for_a_handle_that_several_may_read()
    {
        using var device = ReadDevice();
        using var uses = new Rfqontrol.Generated.HandleUses(device);

        var haveEnded = RunTogether(() => RfqApi.DeviceConfigToJson(device));

        Assert.True(haveEnded, "the call waits for the device");
    }

    [Fact]
    public void Calls_that_take_two_handles_in_opposite_orders_do_not_wait_for_each_other()
    {
        const int rounds = 100_000;
        using var device = ReadDevice();
        using var options = RfqApi.ConversionOptionsNew();

        var haveEnded = RunTogether(
            () => Repeat(rounds, () => RfqApi.ConversionOptionsSetDevice(options, device)),
            // Refused for want of a hardware configuration, once it holds the device and the options.
            () => Repeat(
                rounds,
                () => Assert.Throws<RfqontrolException>(() => RfqApi.Compile("", device, null, 1, options))));

        Assert.True(haveEnded, "the two threads wait for each other");
    }

    [Fact]
    public void A_refused_call_lets_go_of_the_handles_it_took()
    {
        using var device = ReadDevice();
        using var options = RfqApi.ConversionOptionsNew();
        var closed = RfqApi.ConversionOptionsNew();
        closed.Dispose();

        Assert.Throws<ObjectDisposedException>(() => RfqApi.Compile("", device, null, 1, closed));
        var haveEnded = RunTogether(() => RfqApi.ConversionOptionsSetDevice(options, device));

        Assert.True(haveEnded, "the device is still held");
    }

    private static RfqDeviceConfig ReadDevice()
    {
        return RfqApi.DeviceConfigRead(Repository.ReadFile(DevicePath), Rfqontrol.Generated.RfqFormat.Json);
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
        var result = new RfqAcquisitionResult { Label = "c", Protocol = (RfqAcquisitionProtocol)99 };

        Assert.Throws<ArgumentOutOfRangeException>(() => RfqApi.ScheduleRead("{}", (Rfqontrol.Generated.RfqFormat)99));
        Assert.Throws<ArgumentOutOfRangeException>(() => RfqApi.QbloxJoinBits([result], "c"));
    }

    [Fact]
    public void Structs_cross_both_ways_with_their_arrays()
    {
        const string program =
            "qubit q; bit c; c = measure q; output int[8] sign; sign = 1 - 2 * int(c); "
            + "output array[bool, 2] flags; flags[0] = bool(c); flags[1] = true;";
        var result = new RfqAcquisitionResult
        {
            Label = "c",
            Protocol = RfqAcquisitionProtocol.ThresholdedIqIntegration,
            BinMode = RfqBinMode.Append,
            Repetitions = 2,
            Kind = RfqValuesKind.Thresholded,
            Values = [1.0, 0.0],
        };

        using var outputs = RfqApi.ComputeOutputs(program, null, [result], 2);
        Assert.Equal((nuint)2, RfqApi.OutputsGetCount(outputs));
        var flags = RfqApi.OutputsGet(outputs, 0);
        var sign = RfqApi.OutputsGet(outputs, 1);

        Assert.Equal("flags", flags.Name);
        Assert.Equal(RfqOutputType.Bool, flags.OutputType);
        Assert.Equal([2], flags.Shape);
        Assert.Equal([true, true, false, true], flags.Bools);
        Assert.Equal("sign", sign.Name);
        Assert.Equal(RfqOutputType.Int, sign.OutputType);
        Assert.Equal(8u, sign.Width);
        Assert.Equal([-1, 1], sign.Integers);
        Assert.Empty(sign.Bools);

        using var numbers = RfqApi.QbloxJoinBits([result], "c");
        Assert.Equal([1ul, 0ul], RfqApi.NumbersGet(numbers));
    }

    [Fact]
    public void Arrays_that_share_a_length_must_be_as_long_as_each_other()
    {
        using var stretched = RfqApi.OperationStretchDelay(1e-7, ["a", "b"], [0.5, 2.0]);

        Assert.True(!stretched.IsInvalid, "no operation was made");
        Assert.Throws<ArgumentException>(() => RfqApi.OperationStretchDelay(1e-7, ["a", "b"], [0.5]));
    }

    [Fact]
    public void Arrays_in_place_cross_both_ways_and_take_as_many_values_as_they_have_room_for()
    {
        using var chip = RfqTwinApi.ChipRead(Repository.ReadFile(ChipPath), Toml);
        var values = RfqTwinApi.ChipGetValues(chip);
        var coupler = values.Couplers[0];
        Assert.Equal(["q0", "q1"], coupler.Transmons);
        Assert.Equal([80e6, 80e6], coupler.Couplings);

        using var copy = RfqTwinApi.ChipNew(values);
        var copied = RfqTwinApi.ChipGetValues(copy).Couplers[0];
        Assert.Equal(coupler.Transmons, copied.Transmons);
        Assert.Equal(coupler.Couplings, copied.Couplings);

        var withOneCoupling = values with { Couplers = [coupler with { Couplings = [80e6] }] };
        Assert.Throws<ArgumentException>(() => RfqTwinApi.ChipNew(withOneCoupling));
    }

    [Fact]
    public void A_twin_is_started_and_its_rack_answers_with_several_results()
    {
        using var chip = RfqTwinApi.ChipRead(Repository.ReadFile(ChipPath), Toml);
        using var wiring = RfqTwinApi.WiringRead(Repository.ReadFile(WiringPath), Toml);
        using var running = RfqTwinApi.Start(chip, wiring, null);

        var addresses = RfqTwinApi.GetAddresses(running);
        Assert.True(addresses.Cluster is not null, "the twin's cluster has no address");
        Assert.Equal("spi", string.Join(",", addresses.Racks.Select(rack => rack.Name)));
        using var rack = RfqApi.SpiRackConnect(addresses.Racks[0].Address, 5000);
        var voltages = RfqApi.SpiRackGetBatteryVoltages(rack);
        RfqApi.SpiRackAddSpiModule(rack, 1, RfqSpiModuleType.S4g);
        var modules = RfqApi.SpiRackGetModules(rack).Modules;

        Assert.True(voltages.Positive > 0 && voltages.Negative < 0, voltages.ToString());
        Assert.Single(modules);
        Assert.Equal(((byte)1, RfqSpiModuleType.S4g), (modules[0].Address, modules[0].ModuleType));
    }

    [Fact]
    public void A_struct_is_passed_by_value()
    {
        var amplitude = new RfqComplex { Re = 0.4375, Im = -0.15625 };
        using var builder = RfqApi.ScheduleBuilderNew("pulse", 1);
        using var pulse = RfqApi.OperationSquarePulse(amplitude, 2e-8, "q0:mw", null, 0.0);
        RfqApi.ScheduleBuilderAdd(builder, pulse, null, []);
        using var schedule = RfqApi.ScheduleBuilderBuild(builder);

        var json = RfqApi.ScheduleToJson(schedule) ?? "";
        Assert.True(json.Contains("0.4375") && json.Contains("-0.15625"), json);
    }

    [Fact]
    public void The_twins_chip_is_made_of_values_and_read_back()
    {
        var transmon = new RfqTwinTransmon
        {
            Name = "q0",
            Frequency = 4.8e9,
            Anharmonicity = -230e6,
            RabiFrequency = 25e6,
            T1 = 60e-6,
            T2 = 50e-6,
            PhaseDirection = RfqTwinPhaseDirection.Ahead,
            ResidualPopulation = 0.02,
            FrequencyDrift = 1e3,
        };
        var resonator = new RfqTwinResonator
        {
            Name = "q0",
            Frequency = 6.5e9,
            DispersiveShift = -1e6,
            BareFrequency = 6.502e9,
            CriticalAmplitude = 0.5,
            InternalQuality = 1e6,
            CouplingQuality = 2e4,
        };
        var values = new RfqTwinChipValues { Transmons = [transmon], Resonators = [resonator] };

        using var chip = RfqTwinApi.ChipNew(values);
        var read = RfqTwinApi.ChipGetValues(chip);

        Assert.Equal(transmon, read.Transmons.Single());
        Assert.Equal(resonator, read.Resonators.Single());
        Assert.Empty(read.Couplers);
        Assert.Equal(true, read.StaticZz);
        Assert.Null(read.NoiseSeed);

        var slow = values with { Transmons = [transmon with { T2 = 1.0 }] };
        var error = Assert.Throws<RfqontrolException>(() => RfqTwinApi.ChipNew(slow));
        Assert.Equal(ErrorKind.InvalidInput, error.Kind);
        Assert.True(error.Message.Contains("longer than twice its t1"), error.Message);
    }
}
