# Installing

All parts of a release have the same version. They run on Linux (x86_64 and arm64) with glibc 2.34 or later, as Ubuntu 22.04,
Debian 12 and RHEL 9 have, and on macOS 13 or later on Apple silicon (Swift: macOS 14).

## Python

```text
pip install "qrace[all]"
```

It needs Python 3.10 or later, and on most systems a virtual environment.

`qrace` alone has the circuits and the command `qrace`. `qrace[control]`, `qrace[tuner]` and `qrace[backend]` add a part.

## The backend as a service

The [releases on GitHub](https://github.com/qrace-org/qrace/releases) have an installer for each system:

| File | For |
| --- | --- |
| `qrace-backend_<version>_amd64.deb`, `…_arm64.deb` | Debian and Ubuntu |
| `qrace-backend-<version>-macos-arm64.pkg` | macOS |

[Deployment](backend/deployment.md) says how to go on from there. Apple has not checked the one for macOS, so macOS refuses it
until you allow it, in System Settings under Privacy & Security.

## Other languages

Their packages are files of [the same releases](https://github.com/qrace-org/qrace/releases). Download those that you need;
`qrace` is for circuits, `control` for pulses and the simulated chip, and `tuner` for calibration.

| Language | Files | Install with |
| --- | --- | --- |
| JavaScript and TypeScript | `qrace-<version>.tgz`, `qrace-control-….tgz`, `qrace-tuner-….tgz` | `npm install ./<file>` |
| Java | `qrace-java-<version>.tar.gz`, a Maven repository with all three | `maven { url = uri("<its folder>") }` in Gradle, and `io.github.qrace-org:qrace:<version>`, `…:qrace-control:…` or `…:qrace-tuner:…` |
| C# | `Qrace.<version>.nupkg`, `Qrace.Control.…`, `Qrace.Tuner.…` | `dotnet add package Qrace --version <version> --source <the files' folder>` |
| C++ | `qrace-<version>-<system>.tar.gz`, `qrace-control-…`, `qrace-tuner-…` | `PKG_CONFIG_PATH`, set to its `lib/pkgconfig`; or `CMAKE_PREFIX_PATH`, set to its folder (not for `tuner`) |
| R (Linux only) | `qrace_<version>.tar.gz`, `qrace.control_…`, `qrace.tuner_…` | `install.packages("<file>", repos = NULL)` |
| Swift | `qrace-swift-<version>.tar.gz`, `qrace-control-swift-…`, `qrace-tuner-swift-…` | `.package(path: "<its folder>")` |
| Dart | `qrace-dart-<version>.tar.gz`, `qrace-control-dart-…`, `qrace-tuner-dart-…` | `path: <its folder>` in `pubspec.yaml` |
| Ruby | `qrace-<version>-<system>.gem`, `qrace-control-…`, `qrace-tuner-…` | `gem install --local <file>` |
| Go | `qrace-go-<version>.tar.gz`; the other two are [built from the repository](control/reference/go.md) | a `replace` directive to its folder |
| Rust | [the repository](https://github.com/qrace-org/qrace) | `cargo add --git https://github.com/qrace-org/qrace --tag v2027.1.0-rc.3 qrace` |

The reference of each language, under each component in the menu, shows a first program.
