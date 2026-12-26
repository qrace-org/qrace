# Swift

The package is in `bindings/swift`, for Swift 6 or later. It is written by hand over the
[generated low layer](./bindgen.md#swift) of the [C ABI](./c-abi.md). It compiles a program, runs it on a cluster and
starts a [twin](./twin.md); what it does not have yet is on the [roadmap](../roadmap.md#wrappers-in-other-languages).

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

The files are in `crates/twin/twin/examples/data`. For a cluster in the laboratory, leave out the twin and
connect to the address of the cluster: `Cluster.connect(to: "192.168.0.2")`.

## Install

Nothing is published yet. Build the package from a checkout, with a Rust toolchain:

```sh
cd bindings/swift
scripts/build-package.sh   # an archive in packages/, with the libraries for this system
```

Unpack the archive where it can stay, as a program looks for the libraries there when it runs. Then name the folder in
the `Package.swift` of your program:

```text
// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "program",
    platforms: [.macOS(.v14)],
    dependencies: [.package(path: "../rfqontrol")],
    targets: [
        .executableTarget(name: "program", dependencies: [.product(name: "Rfqontrol", package: "rfqontrol")])
    ]
)
```

It runs on Linux with glibc 2.35 or later (x86_64 or arm64) and on macOS 14 or later (arm64).

## Compile a program

| Swift | Gives |
| --- | --- |
| `compile(_:device:hardware:options:)` | A `CompiledInstructions`: `clusters`, the `ClusterInstructions` of each cluster by name, and `generic`, what to set the local oscillators outside the clusters to, by name, as `lo0.frequency`. |
| `DeviceConfig`, `HardwareConfig` | The [device](./device-configuration.md) and the hardware configuration. Each is made with `init(contentsOfFile:)`, read by the end of its name, `.json`, `.yaml` or `.yml`; `init(json:)`; or `init(yaml:)`; and has `toJSON()`. |
| `ClusterInstructions` | What one cluster does. `toJSON()` and `init(json:)` take it to another process. |

All of them are `Sendable`: several tasks may use one. The `CompileOptions` may each be left out:

| Option | What it is |
| --- | --- |
| `repetitions` | How many times the program is run: once if left out. |
| `inputs` | The value of each [`input`](./openqasm.md#inputs), by name: `true`, `3`, `0.5`, or an `Input` of a variable or an array, as `Input([0.1, 0.2])`. A duration is in seconds. |
| `includes` | The text of each [file it includes](./openqasm.md#included-files), by name. |
| `timeStep` | How long [`1dt`](./openqasm.md#the-unit-dt) is, in seconds. |
| `maxOperations` | The most operations the program may come to, those inside loops counted once. |

An array of several dimensions is an `Input` of its values, row by row, and its dimensions:
`Input([7.0, 1.0, 2.0, 7.0], dimensions: [2, 2])`.

```swift
import Rfqontrol

let program = """
    include "stdgates.inc";
    input angle theta;
    qubit q;
    rx(theta) q;
    bit c = measure q;
    """
let device = try DeviceConfig(contentsOfFile: "device.json")
let hardware = try HardwareConfig(contentsOfFile: "hardware.json")
let options = CompileOptions(inputs: ["theta": Input(Double.pi / 2)])

let compiled = try compile(program, device: device, hardware: hardware, options: options)
print(compiled.clusters.keys)
```

## Run it on a cluster

A `Cluster` is an actor: its calls are awaited, and done one after the other from whichever tasks they come. It waits
for the instrument on a thread of its own, so no other task is held up. A timeout is a `Duration`, and 10 seconds if
left out.

| Swift | Gives |
| --- | --- |
| `Cluster.connect(to:timeout:)` | A `Cluster`. The timeout is for the connection, and for each answer after it. |
| `getIdentity()` | An `Identity`: `manufacturer`, `model`, and `serial` and `firmwareVersion`, `nil` if the cluster does not say them. |
| `getModules()` | Each `ClusterModule` by its slot: `slot`, `model` and `isRF`. |
| `prepare(_:)`, `start(_:)` | Nothing. Sets the cluster up, and starts all its sequencers together. |
| `waitUntilDone(_:timeout:)` | Nothing, once every sequencer has stopped. |
| `getResults(_:)` | The [results](#results). |
| `run(_:timeout:)` | The results, after the four steps above with no other call between them. The timeout is that of `waitUntilDone`. |
| `close()` | Nothing. Closes the connection, once the calls before it are done. A call after it is an [error](#errors) of the kind `.connection`. It is closed too when nothing holds the cluster any more. |

Cancelling a task does not stop a call that it has made: the call ends when the cluster is done, or at its timeout.

## Results

The results are by the label of an acquisition, `c` for a bit and `c[0]` for one of a register. Each is an
`AcquisitionResult`, with the `acquisitionProtocol` it was acquired with, the `binMode`, the `repetitions` its values
hold and the `values`, an enum:

| Case | Has |
| --- | --- |
| `.thresholded` | A 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged |
| `.iq` | Points of the IQ plane, each an `IQPoint` of `i` and `q` |
| `.counts` | Counts of triggers |
| `.distribution` | For each `count` of triggers there was, how many repetitions had it, its `occurrences` |
| `.times` | Times, in nanoseconds |
| `.timeTraces` | For each window, the times of its triggers, in nanoseconds |

A value that nothing was acquired for is NaN. See [Results](./qblox-compiler.md#results).

## The twin

| Swift | Gives |
| --- | --- |
| `Chip`, `Wiring` | What the [twin](./twin.md) plays. Each is made with `init(contentsOfFile:)`, for `.toml` too, or `init(toml:)`, and has `toJSON()`. |
| `Twin(chip:wiring:options:)` | A twin. The `TwinOptions` are the name of the `cluster` in the wiring, the `port`, the `seed` of the noise and `modules`, a `ModuleType` by slot. |
| `clusterAddress`, `rackAddresses` | Where the cluster listens, and where each SPI rack does, by name. |
| `stop()` | Nothing. Stops it: its instruments take no more connections. |

Call `stop()` once the clusters that connect to it are used no more, as with `defer` above. Without that, Swift may
stop a twin as soon as the program does not mention it any more, while a cluster is still connected.

## Errors

What the library refuses, and what fails on an instrument, is an `RfqontrolError`. Its `kind` is `.connection`,
`.timeout`, `.protocolViolation`, `.instrument`, `.unsupported`, `.invalidInput`, `.stopped` or `.internalError`. A
mistake in a program has the `line` and the `column` it is at, from 1, and for many refusals a
[`detail`](./errors.md), the text of JSON that says what it is about.

```swift
import Rfqontrol

let device = try DeviceConfig(contentsOfFile: "device.json")
let hardware = try HardwareConfig(contentsOfFile: "hardware.json")
do {
    _ = try compile("qubit q;\nflip q;", device: device, hardware: hardware)
} catch let error as RfqontrolError {
    print("\(error.kind) at line \(error.line): \(error.message)")
}
```

An argument that is no value of its parameter, such as a negative number of repetitions, is an `RfqontrolError` of the
kind `.invalidInput`. A file that cannot be read is the error Foundation has for that.
