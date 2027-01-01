# C\#

The package is in `bindings/csharp`, for .NET 8 or later. It is written by hand over the
[generated low layer](./bindgen.md#c-1) of the [C ABI](./c-abi.md). It compiles programs and schedules, runs them on
a cluster, sets SPI racks and starts a [twin](./twin.md).
The layer is `internal`: a program sees the types of `Qrace.Control` and none of it.

```csharp
using Qrace.Control;

using var device = DeviceConfig.FromFile("device.json");
using var hardware = HardwareConfig.FromFile("hardware.json");
var program = File.ReadAllText("bell.qasm");
var options = new CompileOptions { Repetitions = 100 };
using var compiled = Compiler.Compile(program, device, hardware, options);

using var chip = Chip.FromFile("chip.toml");
using var wiring = Wiring.FromFile("wiring.toml");
using var twin = Twin.Start(chip, wiring);
using var cluster = Cluster.Connect(twin.ClusterAddress);
var results = cluster.Run(compiled.Clusters["cluster"]);
if (results["c[0]"] is ThresholdedResult bits)
{
    Console.WriteLine(string.Join(" ", bits.Values)); // a 0 or a 1 for each repetition
}
```

The files are in `crates/twin/twin/examples/data`. For a cluster in the laboratory, leave out the twin and
connect to the address of the cluster: `Cluster.Connect("192.168.0.2")`.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build it from a checkout, use a Rust toolchain and the .NET 8 SDK:

```sh
cd bindings/csharp
scripts/build-libraries.sh   # the library and its twin, for this system
dotnet pack src              # a package in packages/, for `dotnet add package --source`
```

It runs on Linux with glibc 2.34 or later (x86_64 or arm64) and on macOS (arm64).

## Compile a program

| C# | Gives |
| --- | --- |
| `Compiler.Compile(program, device, hardware, options)` | A `CompiledInstructions`: `Clusters`, the `ClusterInstructions` of each cluster by name, and `Generic`, what to set the local oscillators outside the clusters to, by name, as `lo0.frequency`. |
| `Compiler.ConvertToSchedule(program, options, device)` | The `Schedule` of gates a program is, run `Repetitions` times. The `device` is for a `durationof` or a `stretch` of gates. |
| `Compiler.InspectProgram(program, includes)` | A `ProgramSummary` of what a program declares, without converting it. |
| `DeviceConfig`, `HardwareConfig` | The [device](./device-configuration.md) and the hardware configuration. Each has `FromFile(path)`, read by the end of its name, `.json`, `.yaml` or `.yml`; `FromJson(text)`; `FromYaml(text)`; and `ToJson()`. |
| `ClusterInstructions` | What one cluster does. `ToJson()` and `FromJson(text)` take it to another process. |

The `CompileOptions` may each be left out:

| Option | What it is |
| --- | --- |
| `Repetitions` | How many times the program is run: once if left out. |
| `Inputs` | The value of each [`input`](./openqasm.md#inputs), by name: a `bool`, an `int`, a `long`, a `double`, or an array of them, as an `int[]` or a `double[,]`. A duration is in seconds. |
| `Includes` | The text of each [file it includes](./openqasm.md#included-files), by name. |
| `TimeStep` | How long [`1dt`](./openqasm.md#the-unit-dt) is, in seconds. |
| `MaxOperations` | The most operations the program may come to, those inside loops counted once. |
| `LoopStrategy` | `LoopStrategy.Unrolled` writes every `for` out, pass after pass; left out, one the instrument can loop over is a loop. |

```csharp
using Qrace.Control;

var program = """
    include "stdgates.inc";
    input angle theta;
    qubit q;
    rx(theta) q;
    bit c = measure q;
    """;
using var device = DeviceConfig.FromFile("device.json");
using var hardware = HardwareConfig.FromFile("hardware.json");
var inputs = new Dictionary<string, Input> { ["theta"] = Math.PI / 2 };

using var compiled = Compiler.Compile(program, device, hardware, new CompileOptions { Inputs = inputs });
Console.WriteLine(string.Join(", ", compiled.Clusters.Keys));
```

## Run it on a cluster

Every call waits for the cluster; a program that has other work to do meanwhile gives it to `Task.Run`. The calls on
one cluster are done one after the other, from whichever threads they come. A timeout is a `TimeSpan`, and 10
seconds if left out.

| C# | Gives |
| --- | --- |
| `Cluster.Connect(address, timeout)` | A `Cluster`. The timeout is for the connection, and for each answer after it. |
| `GetIdentity()` | An `Identity`: `Manufacturer`, `Model`, and `Serial` and `FirmwareVersion`, null if the cluster does not say them. |
| `GetModules()` | Each `ClusterModule` by its slot: `Slot`, `Model` and `IsRf`. |
| `Prepare(instructions)`, `Start(instructions)` | Nothing. Sets the cluster up, and starts all its sequencers together. |
| `WaitDone(instructions, timeout)` | Nothing, once every sequencer has stopped. |
| `StopRun()` | Nothing. Stops the run from another thread: see [Stopping a run](./qblox-compiler.md#stopping-a-run). |
| `GetResults(instructions)` | The [results](#results). |
| `Run(instructions, timeout)` | The results, after the four steps above with no other call between them. The timeout is that of `WaitDone`. |
| `Dispose()` | Nothing. Closes the connection. A run under way on another thread fails at its next step. |

## Results

The results are by the label of an acquisition, `c` for a bit and `c[0]` for one of a register. Which record a
result is says what its values are:

| Record | Has |
| --- | --- |
| `ThresholdedResult` | `Values`: a 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged |
| `IqResult` | `Values`: points of the IQ plane, each a `Complex` |
| `CountsResult` | `Values`: counts of triggers |
| `DistributionResult` | `Counts` of triggers, and how many repetitions had each, `Occurrences` |
| `TimesResult` | `Values`: times, in nanoseconds |
| `TimeTracesResult` | `Values`: for each window, the times of its triggers, in nanoseconds |

Each is an `AcquisitionResult`, with the `Protocol` it was acquired with, the `BinMode` and the `Repetitions` its
values hold. A value that nothing was acquired for is `NaN`. See [Results](./qblox-compiler.md#results).

## Schedules

A schedule is built from [operations](./schedule.md), which have the names and units of qblox-scheduler. What may be
left out of a call is an optional argument of it.

| C# | Gives |
| --- | --- |
| `Operation.X(qubit)`, `Operation.SquarePulse(amplitude, duration, port)`, ... | An `Operation`. A gate takes overrides of the device too, as `["amp180"] = 0.2`. |
| `new ScheduleBuilder(name, repetitions, clocks, duration)` | A builder. |
| `Add(operation, placement)`, `Build()` | Places an operation, after the one before it if the `Placement` says nothing else; the `Schedule`. |
| `Operation.Subschedule(schedule)`, `Loop`, `Conditional` | A schedule as one operation, and control flow. |
| `Compiler.CompileToDevice(schedule, device)` | A `TimedSchedule`. |
| `Compiler.CompileTimedSchedule(timed, hardware)` | A `CompiledInstructions`, for `Cluster.Run`. |

`Schedule` and `TimedSchedule` have `FromFile(path)`, `FromJson(text)` and `ToJson()`. `schedule.WithRepetitions(n)` is a copy run `n` times.

```csharp
using Qrace.Control;

using var builder = new ScheduleBuilder();
builder
    .Add(Operation.Reset(["q0"]))
    .Add(Operation.X90("q0"))
    .Add(Operation.Measure(["q0"]));

using var schedule = builder.Build();
using var device = DeviceConfig.FromFile("device.json");
using var timed = Compiler.CompileToDevice(schedule, device);
Console.WriteLine(timed.ToJson());
```

## Sequencers

Each sequencer of a `Cluster` may be [run on its own](./qblox-cluster.md) with Q1ASM that was written by hand. Slots
count from 1 and sequencers from 0. A setting that has parts is taken and given as the text of JSON.

| C# | Gives |
| --- | --- |
| `new Sequence(program, waveforms, weights, acquisitions)` | A sequence, with dictionaries by name of `Waveform(data, index)` and `AcquisitionSpec(numBins, index)`. |
| `Sequence.FromFile(path)`, `Sequence.FromJson(text)` | A sequence read from one of `qblox-instruments`' sequence files. |
| `UploadSequence(slot, sequencer, sequence)`, `ArmSequencer`, `StartSequencer`, `StopSequencer` | Control one sequencer. `StartAllSequencers`, `StopAllSequencers` and `Arm(instructions)` do as named. |
| `GetSequencerStatus(slot, sequencer)`, `WaitForSequencer(slot, sequencer, timeout)` | A `SequencerStatus`. |
| `GetAcquisitions(slot, sequencer)` | Each `SequencerAcquisition` by name: `Index`, the two scope paths and `Bins`. `DeleteAcquisitionData` and `StoreScopeAcquisition` change what is kept. |
| `GetSequencerConfig`, `GetScopeConfig`, `GetIoChannelConfig` and the three `Update...` | The configuration as JSON; a change is a JSON object of values by their JSON pointers. |
| `GetChannelMap`, `SetChannelMap`, and the two of `AcquisitionChannelMap` | A `ChannelMap`: `Path0` and `Path1`. |
| `GetModuleParameter`, `SetModuleParameter`, `SetReferenceSource`, `GetIoChannelScopeData`, `CheckErrorQueue` | As named. |

## SPI racks

The [S4g and D5a modules](./spi-rack.md) of a rack are set over its serial port, with a
`SpiRack.Connect(port, timeout)`. DACs count from 0.

| C# | Gives |
| --- | --- |
| `AddSpiModule(address, SpiModuleType.S4g)`, `GetModules()` | Takes a module into use, and lists them. |
| `SetCurrent`, `GetCurrent`, `SetVoltage`, `GetVoltage` | Amperes of an S4g, volts of a D5a. |
| `AddCouplers(spiConfig)`, `SetCouplerCurrent`, `GetCouplerCurrent` | The current of a [coupler](./spi-rack.md#couplers) by its name. |
| `SetSpan`, `GetSpan`, `GetStepsize` | The range of a DAC, as `Span.MaxBi`. |
| `SetRamp(module, dac, new Ramp(rate, maxStep))`, `GetRamp`, `ClearRamp` | How fast a DAC goes to a value. |
| `StopRamp()`, `IsRamping` | For another thread, while a call ramps. |
| `SetDacsZero`, `GetFirmwareVersion`, `GetTemperature`, `GetBatteryVoltages` | As named. |
| `Dispose()` | Nothing. Closes the connection once the call under way has ended; `StopRamp` still stops its ramp. |

## Outputs

| C# | Gives |
| --- | --- |
| `Compiler.ComputeOutputs(program, results, repetitions, options, device)` | Each [`output`](./openqasm.md) of a program by name: its `Type`, `Width`, `Shape` and `Values`, repetition by repetition. |
| `Compiler.JoinBits(results, register)` | The bits of a register as one number a repetition. |

## The twin

| C# | Gives |
| --- | --- |
| `Chip`, `Wiring` | What the [twin](./twin.md) plays. Each has `FromFile(path)`, for `.toml` too; `FromToml(text)`; and `ToJson()`. |
| `Chip.Create(transmons, resonators, couplers)`, `Wiring.Create(lines)` | The same, [made of values](./twin.md): `Transmon`, `Resonator`, `Coupler`, and in `WiringLines` `Connector`, `Feedline`, `FluxLine`, `BiasLine` and `Crosstalk`. |
| `Twin.Start(chip, wiring, options)` | A `Twin`. The `TwinOptions` are the name of the `Cluster` in the wiring, the `Port`, the `Seed` of the noise, `Modules`, a `ModuleType` by slot, `Idn` and the `OtherClusters` by name. |
| `ClusterAddress`, `RackAddresses`, `OtherClusterAddresses` | Where the cluster listens, and where each SPI rack and each further cluster does, by name. |
| `Dispose()` | Nothing. Stops it: its instruments take no more connections. |

A twin that nothing holds any more is stopped too, whenever memory is cleaned up. Declare it with `using`, as above,
for as long as clusters connect to it.

## Errors

What the library refuses, and what fails on an instrument, is a `ControlException`. Its `Kind` is an
`ErrorKind`: `Connection`, `Timeout`, `Protocol`, `Instrument`, `Unsupported`, `InvalidInput`, `Stopped` or
`InternalError`. A mistake in a program has the `Line` and the `Column` it is at, from 1, and for many refusals a
[`Detail`](./errors.md), the text of JSON that says what it is about.

```csharp
using Qrace.Control;

using var device = DeviceConfig.FromFile("device.json");
using var hardware = HardwareConfig.FromFile("hardware.json");
try
{
    Compiler.Compile("qubit q;\nflip q;", device, hardware);
}
catch (ControlException error)
{
    Console.WriteLine($"{error.Kind} at line {error.Line}: {error.Message}");
}
```

An argument that is no value of its parameter, such as a negative number of repetitions or a null program, is an
`ArgumentException` as elsewhere in .NET, and a call on what was disposed of an `ObjectDisposedException`.
