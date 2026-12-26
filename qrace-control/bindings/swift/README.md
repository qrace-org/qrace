# rfqontrol for Swift

OpenQASM 3 programs compiled for Qblox clusters and run on them, in Swift 6, with no Python. A twin of a chip stands
in where there is no hardware.

> Nothing is published yet: build the package here.

```swift
import Foundation
import Rfqontrol

let device = try DeviceConfig(contentsOfFile: "device.json")
let hardware = try HardwareConfig(contentsOfFile: "hardware.json")
let program = try String(contentsOfFile: "bell.qasm", encoding: .utf8)
let options = CompileOptions(repetitions: 100)
let compiled = try compile(program, device: device, hardware: hardware, options: options)

let chip = try Chip(contentsOfFile: "chip.toml")
let wiring = try Wiring(contentsOfFile: "wiring.toml")
let twin = try Twin(chip: chip, wiring: wiring)
defer { twin.stop() }
let cluster = try await Cluster.connect(to: twin.clusterAddress)
let results = try await cluster.run(compiled.clusters["cluster"]!)
if case .thresholded(let bits) = results["c[0]"]!.values {
    print(bits)  // a 0 or a 1 for each repetition
}
```

The files are in `crates/twin/twin/examples/data` of rfqontrol's repository. It runs on Linux with glibc 2.35 or later
(x86_64 or arm64) and on macOS 14 or later (arm64). The reference, `docs/src/reference/swift.md`, has the rest.

| Folder | What it is |
| --- | --- |
| `Sources/Rfqontrol/` | The package, written by hand over the low layers |
| `generated/` | The low layers of the library and of its twin, from the wrapper generator. Do not edit them: change the generator |
| `Sources/CRfqontrol/`, `Sources/CRfqontrolTwin/` | The C headers of the two, as modules |
| `lib/` | The libraries built for each system, by `scripts/build-libraries.sh` |

Build and test it here, with Swift 6, or at the root of the repository in the toolchain image:

```sh
scripts/test.sh
scripts/test-package.sh
```
