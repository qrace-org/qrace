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

// Compiles a schedule, or reads a timed one, runs it on a cluster and prints what each label measured.
//
//   RunSchedule ADDRESS SCHEDULE HARDWARE [DEVICE]
//
// The files are such as those of crates/interface/rust/examples/data: gates.json with a device configuration, or
// timed_schedule.json without one.

using Qrace.Control;

if (args.Length is not (3 or 4))
{
    Console.Error.WriteLine("usage: RunSchedule ADDRESS SCHEDULE HARDWARE [DEVICE]");
    return 1;
}

using var timed = args.Length == 4 ? CompileForDevice(args[1], args[3]) : TimedSchedule.FromFile(args[1]);
using var hardware = HardwareConfig.FromFile(args[2]);
using var compiled = Compiler.CompileTimedSchedule(timed, hardware);
if (compiled.Clusters.Count != 1)
{
    Console.Error.WriteLine("this example runs a schedule that uses exactly one cluster");
    return 1;
}

using var cluster = Cluster.Connect(args[0]);
foreach (var (label, result) in cluster.Run(compiled.Clusters.Values.Single()))
{
    Console.WriteLine($"{label}: {string.Join(" ", GetValues(result))}");
}
return 0;

static TimedSchedule CompileForDevice(string schedulePath, string devicePath)
{
    using var schedule = Schedule.FromFile(schedulePath);
    using var device = DeviceConfig.FromFile(devicePath);
    return Compiler.CompileToDevice(schedule, device);
}

static IEnumerable<object> GetValues(AcquisitionResult result)
{
    return result switch
    {
        ThresholdedResult bits => bits.Values.Cast<object>(),
        IqResult points => points.Values.Cast<object>(),
        CountsResult counts => counts.Values.Cast<object>(),
        DistributionResult distribution => distribution.Counts.Cast<object>(),
        TimesResult times => times.Values.Cast<object>(),
        TimeTracesResult traces => [$"{traces.Values.Count} windows"],
        _ => [],
    };
}
