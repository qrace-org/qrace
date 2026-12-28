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
}
