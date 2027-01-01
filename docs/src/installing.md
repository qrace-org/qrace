# Installing

All parts of a release have the same version. They run on Linux (x86_64 and arm64) with glibc 2.34 or later, as Ubuntu 22.04,
Debian 12 and RHEL 9 have, and on macOS 13 or later on Apple silicon (Swift: macOS 14).

## Python

```text
pip install "qrace[all]"
```

It needs Python 3.10 or later, and on most systems a virtual environment.

`qrace` alone has the circuits and the command `qrace`. `qrace[control]` adds pulses, and the digital
twin of the instruments and the chip as `qrace.twin`.
`qrace[tuner]` adds calibration.

## Other languages

`qrace` is for circuits, `qrace-control` for pulses and the twin, and `qrace-tuner` for calibration. Install those that you need:

| Language | Install `qrace` with | The other two |
| --- | --- | --- |
| Rust | `cargo add qrace` | Features of the same crate: `cargo add qrace --features control,twin,tuner` |
| Java | `implementation("io.github.qrace-org:qrace:2027.1.4")` in Gradle, from Maven Central | `…:qrace-control:…` and `…:qrace-tuner:…` |
| C# | `dotnet add package Qrace` | `Qrace.Control` and `Qrace.Tuner` |
| Ruby | `gem install qrace` | `qrace-control` and `qrace-tuner` |
| Dart | `dart pub add qrace` | `qrace_control` and `qrace_tuner` |
| Go | `go get github.com/qrace-org/qrace-go@v0.2701.4`, from [qrace-go](https://github.com/qrace-org/qrace-go). It is [Go's form of 2027.1.4](sdk/reference/go.md) | In the same module |
| Swift | [A `Package.swift`](#swift) that names [qrace-swift](https://github.com/qrace-org/qrace-swift) | In the same package |

The packages of these are files of [the release on GitHub](https://github.com/qrace-org/qrace/releases). Download those that you
need:

| Language | Files | Install with |
| --- | --- | --- |
| JavaScript and TypeScript | `qrace-<version>.tgz`, `qrace-control-….tgz`, `qrace-tuner-….tgz` | `npm install ./<file>` |
| C and C++ | `qrace-<version>-<system>.tar.gz`, `qrace-control-…`, `qrace-tuner-…` | `PKG_CONFIG_PATH`, set to its `lib/pkgconfig`; or `CMAKE_PREFIX_PATH`, set to its folder (not for `tuner`) |
| R | `qrace_<version>.tar.gz`, `qrace.control_…`, `qrace.tuner_…` | `install.packages("<file>", repos = NULL)` |

The reference of each language, under each component in the menu, shows a first program.

### Swift

Swift fetches the package by its address. It needs Swift 6.2 or later. This is the `Package.swift` of a program; leave out the
products that yours does not use:

```swift
// swift-tools-version: 6.2
import PackageDescription

let package = Package(
    name: "program",
    platforms: [.macOS(.v14)],
    dependencies: [.package(url: "https://github.com/qrace-org/qrace-swift", exact: "2027.1.4")],
    targets: [
        .executableTarget(
            name: "program",
            dependencies: [
                .product(name: "Qrace", package: "qrace-swift"),
                .product(name: "QraceControl", package: "qrace-swift"),
                .product(name: "QraceTuner", package: "qrace-swift"),
            ]
        )
    ]
)
```

The program goes in `Sources/program/main.swift`, and `swift run` builds and starts it. The first build fetches
the libraries of all three products for every system, more than 100 MB. They become part of the program, so it runs on other
computers without the package.
