# Installing

All parts of a release have the same version. They run on Linux (x86_64 and arm64) with glibc 2.34 or later, as Ubuntu 22.04,
Debian 12 and RHEL 9 have, and on macOS 13 or later on Apple silicon (Swift: macOS 14).

## Python

```text
pip install "qrace[all]"
```

It needs Python 3.10 or later, and on most systems a virtual environment.

`qrace` alone has the circuits and the command `qrace`. `qrace[control]`, `qrace[tuner]`, `qrace[backend]` and `qrace[cloud]`
add a part.

## The backend and the cloud as services

The [releases on GitHub](https://github.com/qrace-org/qrace/releases) have installers:

| File | For |
| --- | --- |
| `qrace-backend_<version>_amd64.deb`, `…_arm64.deb` | Debian and Ubuntu |
| `qrace-backend-<version>-macos-arm64.pkg` | macOS |
| `qrace-cloud_<version>_amd64.deb`, `…_arm64.deb` | Debian and Ubuntu |

How to go on from there is in [the backend's](backend/deployment.md) and [the cloud's](cloud/deployment.md) pages on deployment.
Apple has not checked the one for macOS, so macOS refuses it until you allow it, in System Settings under Privacy & Security.

## Other languages

Their packages are files of [the same releases](https://github.com/qrace-org/qrace/releases). Download those that you need;
`qrace` is for circuits, `control` for pulses and the simulated chip, `tuner` for calibration, and `cloud` for all that a cloud
can be asked.

| Language | Files | Install with |
| --- | --- | --- |
| JavaScript and TypeScript | `qrace-<version>.tgz`, `qrace-control-….tgz`, `qrace-tuner-….tgz`, `qrace-cloud-….tgz` | `npm install ./<file>` |
| Java | `qrace-java-<version>.tar.gz`, a Maven repository with all four | `maven { url = uri("<its folder>") }` in Gradle, and `io.github.qrace-org:qrace:<version>`, `…:qrace-control:…`, `…:qrace-tuner:…` or `…:qrace-cloud:…` |
| C# | `Qrace.<version>.nupkg`, `Qrace.Control.…`, `Qrace.Tuner.…`, `Qrace.Cloud.…` | `dotnet add package Qrace --version <version> --source <the files' folder>` |
| C++ | `qrace-<version>-<system>.tar.gz`, `qrace-control-…`, `qrace-tuner-…`, `qrace-cloud-…` | `PKG_CONFIG_PATH`, set to its `lib/pkgconfig`; or `CMAKE_PREFIX_PATH`, set to its folder (not for `tuner` and `cloud`) |
| R (Linux only) | `qrace_<version>.tar.gz`, `qrace.control_…`, `qrace.tuner_…`, `qrace.cloud_…` | `install.packages("<file>", repos = NULL)` |
| Swift | `qrace-swift-<version>.tar.gz`, `qrace-control-swift-…`, `qrace-tuner-swift-…`, `qrace-cloud-swift-…` | `.package(path: "<its folder>")` |
| Dart | `qrace-dart-<version>.tar.gz`, `qrace-control-dart-…`, `qrace-tuner-dart-…`, `qrace-cloud-dart-…` | `path: <its folder>` in `pubspec.yaml` |
| Ruby | `qrace-<version>-<system>.gem`, `qrace-control-…`, `qrace-tuner-…`, `qrace-cloud-…` | `gem install --local <file>` |
| Go | none: Go fetches [the repository with all four](https://github.com/qrace-org/qrace-go) | `go get github.com/qrace-org/qrace-go@v0.2701.0-rc.4`, which is [Go's form of 2027.1.0-rc.4](sdk/reference/go.md) |
| Rust | [the repository](https://github.com/qrace-org/qrace) | `cargo add --git https://github.com/qrace-org/qrace --tag v2027.1.0-rc.4 qrace` |

The reference of each language, under each component in the menu, shows a first program.
