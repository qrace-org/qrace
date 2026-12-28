# C++

The package is in `bindings/cpp`, headers for C++17 or later. It is written by hand over the
[generated low layer](./bindgen.md#c) of the [C ABI](./c-abi.md). It compiles a program, runs it on a cluster and
starts a [twin](./twin.md); what it does not have yet is on the [roadmap](../roadmap.md#wrappers-in-other-languages).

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

The files are in `crates/twin/twin/examples/data`. For a cluster in the laboratory, leave out the twin and
connect to the address of the cluster: `rfqontrol::Cluster cluster("192.168.0.2")`.

`rfqontrol.hpp` has everything but the twin, which is in `rfqontrol/twin.hpp`. All names below are in the namespace
`rfqontrol`. What is in `rfqontrol::detail` and `rfqontrol::generated` is not for a program to use, and may change.

## Install

Nothing is published yet. Build the package from a checkout, with a Rust toolchain:

```sh
bindings/cpp/scripts/build-package.sh
```

It says which archive it made. In it is a folder with the headers in `include`, the two libraries in `lib`, and the
files of pkg-config and of CMake in `lib/pkgconfig` and `lib/cmake`. Unpack it where you like, and compile a
program with it:

```sh
export PKG_CONFIG_PATH=<folder>/lib/pkgconfig
c++ -std=c++17 bell.cpp $(pkg-config --cflags --libs rfqontrol-twin) -o bell
```

A program without the twin needs only `rfqontrol` there. The program looks for the libraries in that folder when it
runs. The path of the folder must have no space in it: the shell would split what pkg-config gives there. It runs on
Linux with glibc 2.35 or later (x86_64 or arm64) and on macOS (arm64).

With CMake 3.16 or later, name the folder in `CMAKE_PREFIX_PATH` and link the target `rfqontrol::twin`, or
`rfqontrol::rfqontrol` for a program without the twin:

```cmake
find_package(rfqontrol REQUIRED)
add_executable(bell bell.cpp)
target_link_libraries(bell PRIVATE rfqontrol::twin)
```

```sh
cmake -S . -B build -DCMAKE_PREFIX_PATH=<folder>
cmake --build build
```

## Compile a program

| C++ | Gives |
| --- | --- |
| `compile(program, device, hardware, options)` | A `CompiledInstructions`: `clusters`, the `ClusterInstructions` of each cluster by name, and `generic`, what to set the local oscillators outside the clusters to, by name, as `lo0.frequency`. |
| `compile_file(path, device, hardware, options)` | The same, for the program in a file. |
| `DeviceConfig`, `HardwareConfig` | The [device](./device-configuration.md) and the hardware configuration. Each has `from_file(path)`, read by the end of its name, `.json`, `.yaml` or `.yml`; `from_json(text)`; `from_yaml(text)`; and `to_json()`. |
| `ClusterInstructions` | What one cluster does. `to_json()` and `from_json(text)` take it to another process. |

The `CompileOptions` may each be left out:

| Option | What it is |
| --- | --- |
| `repetitions` | How many times the program is run: once if left out. |
| `inputs` | The value of each [`input`](./openqasm.md#inputs), by name: a `bool`, a whole number, a `double`, or a `std::vector` of them. A duration is in seconds. |
| `includes` | The text of each [file it includes](./openqasm.md#included-files), by name. |
| `time_step` | How long [`1dt`](./openqasm.md#the-unit-dt) is, in seconds. |
| `max_operations` | The most operations the program may come to, those inside loops counted once. |

An array of several dimensions is an `Input` of its values, row by row, and its dimensions:
`Input(std::vector<double>{7, 1, 2, 7}, {2, 2})`.

```cpp
#include <iostream>

#include <rfqontrol.hpp>

int main() {
    const auto device = rfqontrol::DeviceConfig::from_file("device.json");
    const auto hardware = rfqontrol::HardwareConfig::from_file("hardware.json");
    rfqontrol::CompileOptions options;
    options.inputs = {{"theta", 1.5708}};

    const auto compiled = rfqontrol::compile(R"(
        include "stdgates.inc";
        input angle theta;
        qubit q;
        rx(theta) q;
        bit c = measure q;
    )", device, hardware, options);
    for (const auto& [name, instructions] : compiled.clusters) {
        std::cout << name << "\n";
    }
}
```

## Run it on a cluster

Every call waits for the cluster. Two threads must not use one `Cluster` at the same time: a program that has other
work to do meanwhile gives the cluster to one thread. A timeout is of `std::chrono`, and 10 seconds if left out.

| C++ | Gives |
| --- | --- |
| `Cluster(address, timeout)` | A connection, which closes when the `Cluster` is destroyed. The timeout is for the connection, and for each answer after it. |
| `get_identity()` | An `Identity`: `manufacturer`, `model`, and `serial` and `firmware_version`, which are empty if the cluster does not say them. |
| `get_modules()` | Each `ClusterModule` by its slot: `slot`, `model` and `is_rf`. |
| `prepare(instructions)`, `start(instructions)` | Nothing. Sets the cluster up, and starts all its sequencers together. |
| `wait_done(instructions, timeout)` | Nothing, once every sequencer has stopped. |
| `get_results(instructions)` | The [results](#results). |
| `run(instructions, timeout)` | The results, after the four steps above. The timeout is that of `wait_done`. |

## Results

The results are by the label of an acquisition, `c` for a bit and `c[0]` for one of a register. Each is an
`AcquisitionResult`, a `std::variant` of these structs. Which it is says what its values are:

| Struct | Has |
| --- | --- |
| `ThresholdedResult` | `values`: a 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged |
| `IqResult` | `values`: points of the IQ plane, each a `std::complex<double>` |
| `CountsResult` | `values`: counts of triggers |
| `DistributionResult` | `counts` of triggers, and how many repetitions had each, `occurrences` |
| `TimesResult` | `values`: times, in nanoseconds |
| `TimeTracesResult` | `values`: for each window, the times of its triggers, in nanoseconds |

Each has the `protocol` it was acquired with, the `bin_mode` and the `repetitions` its values hold. A value that
nothing was acquired for is NaN. See [Results](./qblox-compiler.md#results).

## The twin

| C++ | Gives |
| --- | --- |
| `Chip`, `Wiring` | What the [twin](./twin.md) plays. Each has `from_file(path)`, for `.toml` too; `from_toml(text)`; and `to_json()`. |
| `Twin(chip, wiring, options)` | A twin, which stops when it is destroyed. The `TwinOptions` are the name of the `cluster` in the wiring, the `port`, the `seed` of the noise and `modules`, a `ModuleType` by slot. |
| `cluster_address()`, `rack_addresses()` | Where the cluster listens, and where each SPI rack does, by name. |

Keep the `Twin` for as long as clusters connect to it.

## Errors

What the library refuses, and what fails on an instrument, is an `Error`, which is a `std::runtime_error`. Its
`kind()` is an `ErrorKind`: `connection`, `timeout`, `protocol`, `instrument`, `unsupported`, `invalid_input`,
`stopped` or `internal_error`. A mistake in a program has the `line()` and the `column()` it is at, from 1, and for
many refusals a [`detail()`](./errors.md), the text of JSON that says what it is about.

```cpp
#include <iostream>

#include <rfqontrol.hpp>

int main() {
    const auto device = rfqontrol::DeviceConfig::from_file("device.json");
    const auto hardware = rfqontrol::HardwareConfig::from_file("hardware.json");
    try {
        rfqontrol::compile("qubit q;\nflip q;", device, hardware);
    } catch (const rfqontrol::Error& error) {
        std::cout << "line " << error.line() << ": " << error.what() << "\n";
    }
}
```

An argument that is no value of its parameter, such as a negative number of repetitions or a text with a zero byte
in it, is a `std::invalid_argument`. A file that cannot be read is a `std::runtime_error` that is no `Error`.
