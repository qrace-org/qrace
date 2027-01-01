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

Their packages are files of [the releases on GitHub](https://github.com/qrace-org/qrace/releases). Download those that you need;
`qrace` is for circuits, `control` for pulses and the twin, and `tuner` for calibration.

| Language | Files | Install with |
| --- | --- | --- |
| JavaScript and TypeScript | `qrace-<version>.tgz`, `qrace-control-….tgz`, `qrace-tuner-….tgz` | `npm install ./<file>` |
| Java | `qrace-java-<version>.tar.gz`, a Maven repository with all three | `maven { url = uri("<its folder>") }` in Gradle, and `io.github.qrace-org:qrace:<version>`, `…:qrace-control:…` or `…:qrace-tuner:…` |
| C# | `Qrace.<version>.nupkg`, `Qrace.Control.…`, `Qrace.Tuner.…` | `dotnet add package Qrace --version <version> --source <the files' folder>` |
| C++ | `qrace-<version>-<system>.tar.gz`, `qrace-control-…`, `qrace-tuner-…` | `PKG_CONFIG_PATH`, set to its `lib/pkgconfig`; or `CMAKE_PREFIX_PATH`, set to its folder (not for `tuner`) |
| R (Linux only) | `qrace_<version>.tar.gz`, `qrace.control_…`, `qrace.tuner_…` | `install.packages("<file>", repos = NULL)` |
| Swift | None to download: [qrace-swift](https://github.com/qrace-org/qrace-swift) has all three | [A `Package.swift`](#swift) that names it |
| Dart | `qrace-dart-<version>.tar.gz`, `qrace-control-dart-…`, `qrace-tuner-dart-…` | `path: <its folder>` in `pubspec.yaml` |
| Ruby | `qrace-<version>-<system>.gem`, `qrace-control-…`, `qrace-tuner-…` | `gem install --local <file>` |
| Go | none: Go fetches [the repository with all three](https://github.com/qrace-org/qrace-go) | `go get github.com/qrace-org/qrace-go@v0.2701.0-rc.6`, which is [Go's form of 2027.1.0-rc.6](sdk/reference/go.md) |
| Rust | [the repository](https://github.com/qrace-org/qrace) | `cargo add --git https://github.com/qrace-org/qrace --tag v2027.1.0-rc.6 qrace`, with `--features control,twin,tuner` for those that you need |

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
    dependencies: [.package(url: "https://github.com/qrace-org/qrace-swift", exact: "2027.1.0-rc.6")],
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
