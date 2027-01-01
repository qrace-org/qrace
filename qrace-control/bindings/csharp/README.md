# qrace-control for C\#

OpenQASM 3 programs and schedules compiled for Qblox clusters and run on them, and SPI racks set, in .NET, with no
Python. A digital twin of the instruments and the chip stands in where there is no hardware.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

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

The files are in [`crates/twin/twin/examples/data`](../../crates/twin/twin/examples/data). It needs .NET 8 or
later, on Linux with glibc 2.34 or later (x86_64 or arm64) or on macOS (arm64).
[The reference](../../docs/src/reference/csharp.md) has the rest.

| Folder | What it is |
| --- | --- |
| `src/` | The package, written by hand over the low layers |
| `examples/`, `tests/` | Programs that use the package, and its tests, which run on the emulator |
| `generated/` | The low layers of the library and of its twin, from the [wrapper generator](../../docs/src/reference/bindgen.md). Do not edit them: change the generator |
| `runtimes/` | The libraries built for each system, by `scripts/build-libraries.sh` |

Build and test it here, with the .NET 8 SDK, or at the root of the repository in the
[toolchain image](../../CONTRIBUTING.md):

```sh
scripts/build-libraries.sh
dotnet test tests
scripts/test-package.sh
```
