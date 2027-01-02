# C#

The package is in `bindings/csharp`, for .NET 8 or later. It is written by hand over a low layer that qrace-control's
generator makes from the [C ABI](c-abi.md), and does what [the session](session.md) does in Rust.

```csharp
using Qrace.Tuner;

using var chip = Qrace.Control.Chip.FromFile("chip.toml");
using var wiring = Qrace.Control.Wiring.FromFile("wiring.toml");
using var twin = Qrace.Control.Twin.Start(chip, wiring, new Qrace.Control.TwinOptions { Cluster = "cluster0" });

using var deviceConfig = DeviceConfig.FromFile("device_config.toml");
using var nodeConfig = NodeConfig.FromFile("node_config.toml");
using var hardwareConfig = HardwareConfig.FromFile("hardware.json");
using var session = Session.Open(new SessionOptions
{
    Qubits = ["q06"],
    DeviceConfig = deviceConfig,
    NodeConfig = nodeConfig,
    HardwareConfig = hardwareConfig,
    Clusters = new Dictionary<string, string> { ["cluster0"] = twin.ClusterAddress },
});

foreach (var run in session.Tune("rabi_oscillations"))
{
    foreach (var (name, fit) in run.Fits["q06"])
    {
        Console.WriteLine($"{run.Node}: {name} = {fit.Value}");
    }
}
Console.WriteLine(session.GetDeviceFile()); // the calibrated gates, for qrace-control
```

The files are in `crates/tuner/tests/chips/two_transmons`. The twin is that of qrace-control's package, whose names are
written in full, as both packages have a `DeviceConfig`. With real instruments, leave it out and give the session the
address of each cluster: `["cluster0"] = "192.168.0.2"`.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build it from a checkout, use a Rust toolchain:

```sh
cd bindings/csharp
scripts/build-library.sh   # for the system this runs on
dotnet pack src            # into packages/, a source for `dotnet add package`
```

It is built for Linux (x86_64 or arm64) and macOS (arm64).

## Open a session

`Session.Open(options)` connects to each cluster, and disposing of the session closes the connections.

`DeviceConfig`, `NodeConfig`, `HardwareConfig`, `SpiConfig`, `Limits` and `DeviceState` each have `FromFile(path)`, read
by the end of its name, `FromJson(text)` and `ToJson()`. The hardware configuration also reads YAML, with
`FromYaml(text)`, and the others TOML, with `FromToml(text)`.

| Option | What it is |
| --- | --- |
| `Qubits` | The qubits to tune, which the device file numbers from 0 in this order. |
| `DeviceConfig`, `HardwareConfig` | What is known of the chip, and what its clusters are wired to. |
| `Clusters` | The address of each cluster, by its name in the hardware configuration. |

The others may each be left out:

| Option | What it is |
| --- | --- |
| `NodeConfig` | How each node is run, where its defaults do not do. |
| `Couplers`, `SpiConfig`, `SpiPort` | The couplers to tune, the DAC that biases each, and the port of the SPI rack: a serial port, or `socket://HOST:PORT`. |
| `Start` | The `DeviceState` of an earlier session, to start from. |
| `Output` | The folder to write what is measured and found to. |
| `Timeout` | How long a cluster may take to answer, and to run a program beyond how long it plays: a minute if left out. |
| `DependsOn` | The nodes that each node named here runs after, in place of its own. |
| `Limits` | [How far the session may go](session.md#limits). |

A `Timeout` of more than 49 days is refused.

## Tune

Each method returns once it is done, which may take hours: a program that has more to do calls it in a `Task.Run`.
Threads may share a session. A call waits for the one before it, but while a tune runs any other than `Stop` and
`Dispose` is refused at once.

| C# | Does |
| --- | --- |
| `Tune(target, onProgress)` | Runs a node and those it depends on, for each element that is not calibrated for them yet. Gives a `NodeRun` for each that ran, in order. |
| `RunNodes(nodes, onProgress)` | Runs nodes in the order given, whatever they depend on. |
| `RunNode(node)` | Runs one node, calibrated or not, and gives its `NodeRun`. |
| `Stop()` | Asks a tune to stop before its next node, and a coupler's node, of a tune or of `RunNode`, before its next current. The call that runs it then throws an exception of the kind `Stopped`. |
| `GetDeviceState()` | Gives what was found so far, to save with `ToJson()` or start a later session from. `ToCalibrationSeed()` writes it as the seed file that qrace-runner starts from. |
| `GetDeviceFile()` | Gives the calibrated gates as OpenPulse, for a program of qrace-control to include as `device.inc`. |
| `Dispose()` | Closes the connections. A tune is stopped, as by `Stop()`, and they close as it ends. |

`onProgress`, which may be left out, is told as each node starts and as it ends. It is given the `Node`, its `Elements`
and, once it has run, its `Run`. What it throws stops the tune, and is thrown on once the node in hand has run.
A node whose start was told is in hand, and runs even so.

A `NodeRun` has the `Node`, its `Dataset`, the `Fits` of each element it calibrated, and in `Failures` an exception for
each it did not. A `Fit` is a `Value` and its standard `Error`, null if the fit gives none. A `Dataset` has its `Axes`
and `Variables` by name. A variable is a `ComplexVariable` for I and Q, whose `Values` are of
`System.Numerics.Complex`, or else a `RealVariable`. The last axis varies fastest; `Shape` is the length of each axis.
`Attributes` are each a `JsonElement` of `System.Text.Json`, by name.

## Without an instrument

`Recordings.ReadDataset(folder)` reads a dataset that a session with an `Output` recorded, and
`Recordings.Analyse(node, folder, element)` finds in it what the node would. This reads one of the repository, run from
`qrace-tuner/crates/tuner/tests/chips/two_transmons`:

```csharp
using Qrace.Tuner;

var folder = "../../data/resonator_spectroscopy/20240904-151511-375";
var fits = Recordings.Analyse("resonator_spectroscopy", folder, "q06");
Console.WriteLine(fits["frequency"].Value);
```

## Errors

What the library refuses, and what fails on an instrument, is a `TunerException`. Its `Message` says why, and
its `Kind` what went wrong: `Connection`, `Timeout`, `Protocol`, `Instrument`, `Unsupported`, `InvalidInput`, `Stopped`,
`Io`, `AnalysisFailed` or `InternalError`. An argument that cannot be used is an `ArgumentException` with its name, a
call on a session that is disposed of an `ObjectDisposedException`, and a file that cannot be read an exception of
.NET's.
