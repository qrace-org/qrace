# C\#

The package is in `bindings/csharp`, for .NET 8 or later. It is written by hand over the
[generated low layer](./bindgen.md#c-1) of the [C ABI](./c-abi.md). It compiles a program, runs it on a cluster and
starts a [twin](./twin.md); what it does not have yet is on the [roadmap](../roadmap.md#wrappers-in-other-languages).
The layer is `internal`: a program sees the types of `Rfqontrol` and none of it.

```csharp
using Rfqontrol;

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

`Placeholder.Rfqontrol` stands for the name of the package, which is not chosen yet, and nothing is published.
Until it is, build it from a checkout, with a Rust toolchain and the .NET 8 SDK:

```sh
cd bindings/csharp
scripts/build-libraries.sh   # the library and its twin, for this system
dotnet pack src              # a package in packages/, for `dotnet add package --source`
```

It runs on Linux with glibc 2.35 or later (x86_64 or arm64) and on macOS (arm64).

## Compile a program

| C# | Gives |
| --- | --- |
| `Compiler.Compile(program, device, hardware, options)` | A `CompiledInstructions`: `Clusters`, the `ClusterInstructions` of each cluster by name, and `Generic`, what to set the local oscillators outside the clusters to, by name, as `lo0.frequency`. |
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

```csharp
using Rfqontrol;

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

## The twin

| C# | Gives |
| --- | --- |
| `Chip`, `Wiring` | What the [twin](./twin.md) plays. Each has `FromFile(path)`, for `.toml` too; `FromToml(text)`; and `ToJson()`. |
| `Twin.Start(chip, wiring, options)` | A `Twin`. The `TwinOptions` are the name of the `Cluster` in the wiring, the `Port`, the `Seed` of the noise and `Modules`, a `ModuleType` by slot. |
| `ClusterAddress`, `RackAddresses` | Where the cluster listens, and where each SPI rack does, by name. |
| `Dispose()` | Nothing. Stops it: its instruments take no more connections. |

A twin that nothing holds any more is stopped too, whenever memory is cleaned up. Declare it with `using`, as above,
for as long as clusters connect to it.

## Errors

What the library refuses, and what fails on an instrument, is an `RfqontrolException`. Its `Kind` is an
`ErrorKind`: `Connection`, `Timeout`, `Protocol`, `Instrument`, `Unsupported`, `InvalidInput`, `Stopped` or
`InternalError`. A mistake in a program has the `Line` and the `Column` it is at, from 1, and for many refusals a
[`Detail`](./errors.md), the text of JSON that says what it is about.

```csharp
using Rfqontrol;

using var device = DeviceConfig.FromFile("device.json");
using var hardware = HardwareConfig.FromFile("hardware.json");
try
{
    Compiler.Compile("qubit q;\nflip q;", device, hardware);
}
catch (RfqontrolException error)
{
    Console.WriteLine($"{error.Kind} at line {error.Line}: {error.Message}");
}
```

An argument that is no value of its parameter, such as a negative number of repetitions or a null program, is an
`ArgumentException` as elsewhere in .NET, and a call on what was disposed of an `ObjectDisposedException`.
