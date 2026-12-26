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

// Checks the generated layer against the built library. Run it from the root of the
// repository, with the library where the system looks for one.

namespace Rfqontrol.Tests;

using System;
using System.IO;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Text.Json;
using System.Threading;
using Rfqontrol.Generated;
using RfqontrolTwin.Generated;

internal static class Program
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

    private static int Main()
    {
        var tests = new (string Name, Action Run)[]
        {
            ("the version is that of the library's source", TheVersionIsThatOfTheSource),
            ("a syntax error is an exception with its line and column", ASyntaxErrorHasItsPlace),
            ("an error is read on the thread that failed", AnErrorIsReadOnItsThread),
            ("a handle is used, closed early, and refused after", AHandleIsClosedEarly),
            ("a handle nobody holds is let go of, for the collector to free", AHandleNobodyHoldsIsLetGoOf),
            ("a call waits for a handle another thread is using", ACallWaitsForAHandleInUse),
            ("calls that take two handles in opposite orders do not wait for each other", OppositeOrdersDoNotDeadlock),
            ("a refused call lets go of the handles it took", ARefusedCallLetsGoOfItsHandles),
            ("a value no enum has is refused", AValueNoEnumHasIsRefused),
            ("structs cross both ways with their arrays", StructsCrossBothWays),
            ("arrays that share a length must be as long as each other", ArraysShareALength),
            ("a struct is passed by value", AStructIsPassedByValue),
            ("the twin's chip is made of values and read back", TheTwinsChipIsReadBack),
            ("arrays in place cross both ways, and take as many values as they have room for", ArraysInPlaceCross),
            ("a twin is started, and its rack answers with several results", ATwinIsStarted),
        };
        var failures = 0;
        foreach (var (name, run) in tests)
        {
            try
            {
                run();
                Console.WriteLine($"ok   {name}");
            }
            catch (Exception error)
            {
                failures++;
                Console.WriteLine($"FAIL {name}: {error}");
            }
        }
        Console.WriteLine($"{tests.Length - failures} passed, {failures} failed");
        return failures == 0 ? 0 : 1;
    }

    private static void TheVersionIsThatOfTheSource()
    {
        using var abi = JsonDocument.Parse(File.ReadAllText(AbiPath));
        AssertEqual(abi.RootElement.GetProperty("version").GetString(), RfqApi.Version);
    }

    private static void ASyntaxErrorHasItsPlace()
    {
        var error = AssertThrows<RfqException>(() => RfqApi.QasmParse(BrokenProgram));

        AssertEqual(RfqStatus.InvalidInput, error.Kind);
        AssertEqual((3u, 3u), (error.Line, error.Column));
        Assert(error.Message.Contains("line 3, column 3"), error.Message);
    }

    private static void AnErrorIsReadOnItsThread()
    {
        var programs = new[] { "¤", BrokenProgram };
        var places = new[] { (1u, 1u), (3u, 3u) };
        var misplaced = new int[2];
        var threads = programs.Select((program, index) => new Thread(() =>
        {
            for (var round = 0; round < 200; round++)
            {
                var error = AssertThrows<RfqException>(() => RfqApi.QasmParse(program));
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

        AssertEqual((0, 0), (misplaced[0], misplaced[1]));
    }

    private static void AHandleIsClosedEarly()
    {
        var schedule = RfqApi.ConvertToSchedule(File.ReadAllText(ProgramPath), null);
        var json = RfqApi.ScheduleToJson(schedule);
        Assert(json is not null && json.StartsWith('{'), json ?? "null");

        schedule.Dispose();
        schedule.Dispose();

        Assert(schedule.IsClosed, "the schedule is still open");
        AssertThrows<ObjectDisposedException>(() => RfqApi.ScheduleToJson(schedule));
    }

    private static void AHandleNobodyHoldsIsLetGoOf()
    {
        var handles = MakeHandlesNobodyHolds();

        GC.Collect();
        GC.WaitForPendingFinalizers();
        GC.Collect();

        AssertEqual(0, handles.Count(handle => handle.IsAlive));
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

    private static void ACallWaitsForAHandleInUse()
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

        Assert(wasInspected, "the options were changed while a call was reading them");
    }

    private static void OppositeOrdersDoNotDeadlock()
    {
        const int rounds = 100_000;
        using var device = ReadDevice();
        using var options = RfqApi.ConversionOptionsNew();

        var haveEnded = RunTogether(
            () => Repeat(rounds, () => RfqApi.ConversionOptionsSetDevice(options, device)),
            // Refused for want of a hardware configuration, once it holds the device and the options.
            () => Repeat(rounds, () => AssertThrows<RfqException>(() => RfqApi.Compile("", device, null, 1, options))));

        Assert(haveEnded, "the two threads wait for each other");
    }

    private static void ARefusedCallLetsGoOfItsHandles()
    {
        using var device = ReadDevice();
        using var options = RfqApi.ConversionOptionsNew();
        var closed = RfqApi.ConversionOptionsNew();
        closed.Dispose();

        AssertThrows<ObjectDisposedException>(() => RfqApi.Compile("", device, null, 1, closed));
        var haveEnded = RunTogether(() => RfqApi.ConversionOptionsSetDevice(options, device));

        Assert(haveEnded, "the device is still held");
    }

    private static RfqDeviceConfig ReadDevice()
    {
        return RfqApi.DeviceConfigRead(File.ReadAllText(DevicePath), Rfqontrol.Generated.RfqFormat.Json);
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

    private static void AValueNoEnumHasIsRefused()
    {
        var result = new RfqAcquisitionResult { Label = "c", Protocol = (RfqAcquisitionProtocol)99 };

        AssertThrows<ArgumentOutOfRangeException>(() => RfqApi.ScheduleRead("{}", (Rfqontrol.Generated.RfqFormat)99));
        AssertThrows<ArgumentOutOfRangeException>(() => RfqApi.QbloxJoinBits([result], "c"));
    }

    private static void StructsCrossBothWays()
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
        AssertEqual((nuint)2, RfqApi.OutputsGetCount(outputs));
        var flags = RfqApi.OutputsGet(outputs, 0);
        var sign = RfqApi.OutputsGet(outputs, 1);

        AssertEqual("flags", flags.Name);
        AssertEqual(RfqOutputType.Bool, flags.OutputType);
        Assert(flags.Shape.SequenceEqual(new nuint[] { 2 }), string.Join(",", flags.Shape));
        Assert(flags.Bools.SequenceEqual(new[] { true, true, false, true }), string.Join(",", flags.Bools));
        AssertEqual("sign", sign.Name);
        AssertEqual(RfqOutputType.Int, sign.OutputType);
        AssertEqual(8u, sign.Width);
        Assert(sign.Integers.SequenceEqual(new long[] { -1, 1 }), string.Join(",", sign.Integers));
        AssertEqual(0, sign.Bools.Length);

        using var numbers = RfqApi.QbloxJoinBits([result], "c");
        Assert(RfqApi.NumbersGet(numbers).SequenceEqual(new ulong[] { 1, 0 }), "the bits of c");
    }

    private static void ArraysShareALength()
    {
        using var stretched = RfqApi.OperationStretchDelay(1e-7, ["a", "b"], [0.5, 2.0]);

        Assert(!stretched.IsInvalid, "no operation was made");
        AssertThrows<ArgumentException>(() => RfqApi.OperationStretchDelay(1e-7, ["a", "b"], [0.5]));
    }

    private static void ArraysInPlaceCross()
    {
        using var chip = RfqTwinApi.ChipRead(File.ReadAllText(ChipPath), Toml);
        var values = RfqTwinApi.ChipGetValues(chip);
        var coupler = values.Couplers[0];
        Assert(coupler.Transmons.SequenceEqual(new string?[] { "q0", "q1" }), string.Join(",", coupler.Transmons));
        Assert(coupler.Couplings.SequenceEqual(new[] { 80e6, 80e6 }), string.Join(",", coupler.Couplings));

        using var copy = RfqTwinApi.ChipNew(values);
        var copied = RfqTwinApi.ChipGetValues(copy).Couplers[0];
        Assert(copied.Transmons.SequenceEqual(coupler.Transmons), string.Join(",", copied.Transmons));
        Assert(copied.Couplings.SequenceEqual(coupler.Couplings), string.Join(",", copied.Couplings));

        var withOneCoupling = values with { Couplers = [coupler with { Couplings = [80e6] }] };
        AssertThrows<ArgumentException>(() => RfqTwinApi.ChipNew(withOneCoupling));
    }

    private static void ATwinIsStarted()
    {
        using var chip = RfqTwinApi.ChipRead(File.ReadAllText(ChipPath), Toml);
        using var wiring = RfqTwinApi.WiringRead(File.ReadAllText(WiringPath), Toml);
        using var running = RfqTwinApi.Start(chip, wiring, null);

        var addresses = RfqTwinApi.GetAddresses(running);
        Assert(addresses.Cluster is not null, "the twin's cluster has no address");
        AssertEqual("spi", string.Join(",", addresses.Racks.Select(rack => rack.Name)));
        using var rack = RfqApi.SpiRackConnect(addresses.Racks[0].Address, 5000);
        var voltages = RfqApi.SpiRackGetBatteryVoltages(rack);
        RfqApi.SpiRackAddSpiModule(rack, 1, RfqSpiModuleType.S4g);
        var modules = RfqApi.SpiRackGetModules(rack).Modules;

        Assert(voltages.Positive > 0 && voltages.Negative < 0, voltages.ToString());
        AssertEqual(1, modules.Length);
        AssertEqual(((byte)1, RfqSpiModuleType.S4g), (modules[0].Address, modules[0].ModuleType));
    }

    private static void AStructIsPassedByValue()
    {
        var amplitude = new RfqComplex { Re = 0.4375, Im = -0.15625 };
        using var builder = RfqApi.ScheduleBuilderNew("pulse", 1);
        using var pulse = RfqApi.OperationSquarePulse(amplitude, 2e-8, "q0:mw", null, 0.0);
        RfqApi.ScheduleBuilderAdd(builder, pulse, null, []);
        using var schedule = RfqApi.ScheduleBuilderBuild(builder);

        var json = RfqApi.ScheduleToJson(schedule) ?? "";
        Assert(json.Contains("0.4375") && json.Contains("-0.15625"), json);
    }

    private static void TheTwinsChipIsReadBack()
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

        AssertEqual(transmon, read.Transmons.Single());
        AssertEqual(resonator, read.Resonators.Single());
        AssertEqual(0, read.Couplers.Length);
        AssertEqual(true, read.StaticZz);
        AssertEqual(null, read.NoiseSeed);

        var slow = values with { Transmons = [transmon with { T2 = 1.0 }] };
        var error = AssertThrows<RfqTwinException>(() => RfqTwinApi.ChipNew(slow));
        AssertEqual(RfqTwinStatus.InvalidInput, error.Kind);
        Assert(error.Message.Contains("longer than twice its t1"), error.Message);
    }

    private static void Assert(bool isTrue, string message)
    {
        if (!isTrue)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static void AssertEqual<T>(T expected, T actual)
    {
        Assert(Equals(expected, actual), $"expected {expected}, got {actual}");
    }

    private static TError AssertThrows<TError>(Action action)
        where TError : Exception
    {
        try
        {
            action();
        }
        catch (TError error)
        {
            return error;
        }
        throw new InvalidOperationException($"no {typeof(TError).Name} was thrown");
    }
}
