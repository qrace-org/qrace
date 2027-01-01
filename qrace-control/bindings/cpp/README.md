# qrace-control for C++

OpenQASM 3 programs and schedules compiled for Qblox clusters and run on them, and SPI racks set, in C++17, with no
Python. A digital twin of the instruments and the chip stands in where there is no hardware.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

```cpp
#include <iostream>
#include <variant>

#include <qrace_control.hpp>
#include <qrace_control/twin.hpp>

int main() {
    const auto device = qrace::control::DeviceConfig::from_file("device.json");
    const auto hardware = qrace::control::HardwareConfig::from_file("hardware.json");
    qrace::control::CompileOptions options;
    options.repetitions = 100;
    const auto compiled = qrace::control::compile_file("bell.qasm", device, hardware, options);

    const auto chip = qrace::control::Chip::from_file("chip.toml");
    const auto wiring = qrace::control::Wiring::from_file("wiring.toml");
    const qrace::control::Twin twin(chip, wiring);
    qrace::control::Cluster cluster(twin.cluster_address());
    const auto results = cluster.run(compiled.clusters.at("cluster"));
    for (const double bit : std::get<qrace::control::ThresholdedResult>(results.at("c[0]")).values) {
        std::cout << bit << " ";  // a 0 or a 1 for each repetition
    }
}
```

The files are in [`crates/twin/twin/examples/data`](../../crates/twin/twin/examples/data). It runs on Linux with
glibc 2.34 or later (x86_64 or arm64) and on macOS (arm64). [The reference](../../docs/src/reference/cpp.md) has the
rest.

| Folder | What it is |
| --- | --- |
| `include/` | The package, headers written by hand over the low layers |
| `examples/`, `tests/` | Programs that use the package, and its tests, which run on the emulator |
| `generated/` | The low layers of the library and of its twin, from the [wrapper generator](../../docs/src/reference/bindgen.md). Do not edit them: change the generator |
| `pkgconfig/`, `cmake/` | What pkg-config and CMake read of the package to find it |
| `packages/` | The package put together with its libraries, by `scripts/build-package.sh` |

Build and test it here, with a C++17 compiler and pkg-config, or at the root of the repository in the
[toolchain image](../../CONTRIBUTING.md):

```sh
scripts/build-package.sh
scripts/test.sh
```

`scripts/test-cmake.sh` builds the tests and the examples with CMake against the package it finds. It takes
the archive that `build-package.sh` named, or builds one.
