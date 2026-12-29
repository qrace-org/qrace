# qrace-tuner for .NET

Superconducting qubits tuned up through qrace-control, in .NET 8 or later, with no Python: on real instruments, or on the
twin of qrace-control's own package.

> `Qrace.Tuner` stands for the name of the package, which is not chosen yet. Nothing is published: build
> the package here.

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

The files are in `crates/tuner/tests/chips/two_transmons` of qrace-tuner's repository. The reference,
`docs/src/reference/csharp.md`, has the rest.

| Folder | What it is |
| --- | --- |
| `src/`, `examples/` | The package, written by hand over the low layer |
| `generated/` | The low layer, from qrace-control's wrapper generator. Do not edit it: `CONTRIBUTING.md` says how it is made |
| `runtimes/` | The library built for each system, by `scripts/build-library.sh` |

Build and test it with a Rust toolchain and the .NET 8 SDK. The tests build qrace-control's package too, for its twin:

```sh
scripts/test.sh
```
