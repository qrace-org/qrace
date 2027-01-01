# qrace-control for Swift

OpenQASM 3 programs compiled for Qblox clusters and run on them, in Swift 6.2, with no Python. A digital twin of the
instruments and the chip stands in where there is no hardware.

> [Installing](https://qrace-org.github.io/qrace/latest/installing.html#swift) has the `Package.swift` to use it with.

```swift
import Foundation
import QraceControl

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

The files are in qrace-control's `crates/twin/twin/examples/data`. It runs on Linux with glibc 2.34 or later
(x86_64 or arm64) and on macOS 14 or later (arm64).
[The reference](https://qrace-org.github.io/qrace/latest/control/reference/swift.html) has the rest.

| Folder | What it is |
| --- | --- |
| `Sources/QraceControl/` | The package, written by hand over the low layers |
| `generated/` | The low layers of the library and of its twin, from the wrapper generator. Do not edit them: change the generator |
| `lib/` | The libraries with their C headers, each an artifact bundle, built by `scripts/build-libraries.sh` |

Build and test it here, with Swift 6.2, or at the root of the repository in the toolchain image:

```sh
scripts/test.sh
scripts/test-examples.sh
```
