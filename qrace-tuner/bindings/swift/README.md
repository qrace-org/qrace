# rfqontrol-tuner for Swift

Superconducting qubits tuned up through rfqontrol, in Swift 6, with no Python: on real instruments, or on the twin of
rfqontrol's own package.

> Nothing is published yet: build the package here.

```swift
import RfqontrolTuner

import struct Rfqontrol.Chip
import class Rfqontrol.Twin
import struct Rfqontrol.TwinOptions
import struct Rfqontrol.Wiring

let chip = try Chip(contentsOfFile: "chip.toml")
let wiring = try Wiring(contentsOfFile: "wiring.toml")
let twin = try Twin(chip: chip, wiring: wiring, options: TwinOptions(cluster: "cluster0"))
defer { twin.stop() }

let session = try await Session(
    qubits: ["q06"],
    deviceConfig: DeviceConfig(contentsOfFile: "device_config.toml"),
    hardwareConfig: HardwareConfig(contentsOfFile: "hardware.json"),
    clusters: ["cluster0": twin.clusterAddress],
    nodeConfig: NodeConfig(contentsOfFile: "node_config.toml")
)
defer { session.close() }
for run in try await session.tune("rabi_oscillations") {
    for (name, fit) in run.fits["q06"] ?? [:] {
        print("\(run.node): \(name) = \(fit.value)")
    }
}
print(try await session.getDeviceFile())  // the calibrated gates, for rfqontrol
```

The files are in `crates/tuner/tests/chips/two_transmons` of rfqontrol-tuner's repository. The reference,
`docs/src/reference/swift.md`, has the rest.

| Folder | What it is |
| --- | --- |
| `Sources/RfqontrolTuner/` | The package, written by hand over the low layer |
| `generated/` | The low layer, from rfqontrol's wrapper generator. Do not edit it: `CONTRIBUTING.md` says how it is made |
| `Sources/CRfqontrolTuner/` | The C header, as a module |
| `lib/` | The library built for each system, by `scripts/build-library.sh` |

Build and test it with a Rust toolchain and Swift 6. The tests build rfqontrol's package too, for its twin:

```sh
scripts/build-package.sh
scripts/test.sh
```
