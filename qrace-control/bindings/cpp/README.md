# rfqontrol for C++

OpenQASM 3 programs and schedules compiled for Qblox clusters and run on them, and SPI racks set, in C++17, with no
Python. A twin of a chip stands in where there is no hardware.

> Nothing is published yet: build the package here.

```cpp
#include <iostream>
#include <variant>

#include <rfqontrol.hpp>
#include <rfqontrol/twin.hpp>

int main() {
    const auto device = rfqontrol::DeviceConfig::from_file("device.json");
    const auto hardware = rfqontrol::HardwareConfig::from_file("hardware.json");
    rfqontrol::CompileOptions options;
    options.repetitions = 100;
    const auto compiled = rfqontrol::compile_file("bell.qasm", device, hardware, options);

    const auto chip = rfqontrol::Chip::from_file("chip.toml");
    const auto wiring = rfqontrol::Wiring::from_file("wiring.toml");
    const rfqontrol::Twin twin(chip, wiring);
    rfqontrol::Cluster cluster(twin.cluster_address());
    const auto results = cluster.run(compiled.clusters.at("cluster"));
    for (const double bit : std::get<rfqontrol::ThresholdedResult>(results.at("c[0]")).values) {
        std::cout << bit << " ";  // a 0 or a 1 for each repetition
    }
}
```

The files are in [`crates/twin/twin/examples/data`](../../crates/twin/twin/examples/data). It runs on Linux with
glibc 2.35 or later (x86_64 or arm64) and on macOS (arm64). [The reference](../../docs/src/reference/cpp.md) has the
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

`scripts/test-cmake.sh` builds the tests and the examples with CMake against the package it finds. The toolchain
image has no CMake: run it where there is one, with the archive that `build-package.sh` named.
