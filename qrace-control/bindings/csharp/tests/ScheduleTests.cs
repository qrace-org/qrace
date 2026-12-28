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

using Rfqontrol.Tests.Utils;

namespace Rfqontrol.Tests;

public class ScheduleTests
{
    private const string Data = "crates/interface/rust/examples/data";

    [Fact]
    public void Every_operation_has_the_arguments_of_the_Python_wrapper()
    {
        using var required = Schedule.FromFile(Repository.GetPath("bindings/fixtures/operations_required.json"));
        using var full = Schedule.FromFile(Repository.GetPath("bindings/fixtures/operations_full.json"));
        using var builtRequired = GoldenSchedules.BuildRequired();
        using var builtFull = GoldenSchedules.BuildFull();

        Assert.Equal(required.ToJson(), builtRequired.ToJson());
        Assert.Equal(full.ToJson(), builtFull.ToJson());
    }

    [Fact]
    public void A_schedule_built_in_code_is_compiled_and_runs_on_a_cluster()
    {
        using var device = DeviceConfig.FromFile(Repository.GetPath($"{Data}/device_config.yaml"));
        using var hardware = HardwareConfig.FromFile(Repository.GetPath($"{Data}/hardware_config.json"));
        using var builder = new ScheduleBuilder("run", repetitions: 4);
        builder
            .Add(Operation.Reset(["q0"]))
            .Add(Operation.X("q0"))
            .Add(Operation.Measure(["q0"], averageSegmentRepetitions: false));
        using var schedule = builder.Build();

        using var timed = Compiler.CompileToDevice(schedule, device);
        using var compiled = Compiler.CompileTimedSchedule(timed, hardware);
        using var emulator = new Emulator("qblox", "--port", "0", "--module", "2=qcm-rf", "--module", "4=qrm-rf");
        using var cluster = Cluster.Connect(emulator.Address);
        var results = cluster.Run(compiled.Clusters["cluster0"]);
        using var again = TimedSchedule.FromJson(timed.ToJson());

        Assert.NotEmpty(results);
        Assert.Equal(timed.ToJson(), again.ToJson());
    }

    [Fact]
    public void What_the_library_refuses_is_an_error()
    {
        Assert.Throws<RfqontrolException>(() => Operation.IdlePulse(-1e-9));
        Assert.Throws<RfqontrolException>(() => Operation.Cz("q0", "q0"));
        Assert.Throws<RfqontrolException>(() => Operation.Measure([]));
        Assert.Throws<ArgumentOutOfRangeException>(() => Operation.Loop(Operation.X("q0"), -1));
        using var builder = new ScheduleBuilder();
        builder.Add(Operation.X("q0"), new Placement { RefOp = "later" });
        Assert.Throws<RfqontrolException>(builder.Build);
    }
    [Fact]
    public void A_program_is_converted_to_a_schedule_that_runs_as_often_as_said()
    {
        const string program = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit q;\nfor int i in [0:3] { delay[i * 20ns + 40ns] q; x q; }";

        using var converted = Compiler.ConvertToSchedule(program, new CompileOptions { Repetitions = 7 });
        using var unrolled = Compiler.ConvertToSchedule(
            program, new CompileOptions { Repetitions = 7, LoopStrategy = LoopStrategy.Unrolled });
        using var copied = converted.WithRepetitions(3);

        Assert.Contains("\"repetitions\":7", converted.ToJson());
        Assert.NotEqual(converted.ToJson(), unrolled.ToJson());
        Assert.Contains("\"repetitions\":3", copied.ToJson());
        Assert.Throws<RfqontrolException>(() => converted.WithRepetitions(0));
    }

    [Fact]
    public void A_program_is_inspected_without_converting_it()
    {
        var summary = Compiler.InspectProgram(
            "qubit[100] q;\ninclude \"mine.inc\";\ndefcal measure $3 -> bit { }",
            new Dictionary<string, string> { ["mine.inc"] = "creg e[4]; x $9;" });

        Assert.Equal([new RegisterSummary("q", 100, true)], summary.QubitRegisters);
        Assert.Equal([new RegisterSummary("e", 4, true)], summary.BitRegisters);
        Assert.Equal(9, summary.HighestHardwareQubit);
        var calibration = Assert.Single(summary.Calibrations);
        Assert.Equal(("measure", 0, true), (calibration.Name, calibration.ArgumentCount, calibration.HasResult));
        Assert.Equal(["$3"], calibration.Qubits);
        Assert.Null(Compiler.InspectProgram("qubit q;").HighestHardwareQubit);
    }
}
