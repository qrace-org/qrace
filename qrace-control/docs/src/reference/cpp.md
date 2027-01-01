# C++

The package is in `bindings/cpp`, headers for C++17 or later. It is written by hand over the
[generated low layer](./bindgen.md#c) of the [C ABI](./c-abi.md). It compiles programs and schedules, runs them on
a cluster, sets SPI racks and starts a [twin](./twin.md).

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

The files are in `crates/twin/twin/examples/data`. For a cluster in the laboratory, leave out the twin and
connect to the address of the cluster: `qrace::control::Cluster cluster("192.168.0.2")`.

`qrace_control.hpp` has everything but the twin, which is in `qrace_control/twin.hpp`. All names below are in the namespace
`qrace::control`. What is in `qrace::control::detail` and `qrace_control::generated` is not for a program to use, and may change.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build the package from a checkout, use a Rust toolchain:

```sh
bindings/cpp/scripts/build-package.sh
```

It says which archive it made. In it is a folder with the headers in `include`, the two libraries in `lib`, and the
files of pkg-config and of CMake in `lib/pkgconfig` and `lib/cmake`. Unpack it where you like, and compile a
program with it:

```sh
export PKG_CONFIG_PATH=<folder>/lib/pkgconfig
c++ -std=c++17 bell.cpp $(pkg-config --cflags --libs qrace-twin) -o bell
```

A program without the twin needs only `qrace-control` there. The program looks for the libraries in that folder when it
runs. The path of the folder must have no space in it: the shell would split what pkg-config gives there. It runs on
Linux with glibc 2.34 or later (x86_64 or arm64) and on macOS (arm64).

With CMake 3.16 or later, name the folder in `CMAKE_PREFIX_PATH` and link the target `qrace::twin`, or
`qrace::control` for a program without the twin:

```cmake
find_package(qrace-control REQUIRED)
add_executable(bell bell.cpp)
target_link_libraries(bell PRIVATE qrace::twin)
```

```sh
cmake -S . -B build -DCMAKE_PREFIX_PATH=<folder>
cmake --build build
```

## Compile a program

| C++ | Gives |
| --- | --- |
| `compile(program, device, hardware, options)` | A `CompiledInstructions`: `clusters`, the `ClusterInstructions` of each cluster by name, and `generic`, what to set the local oscillators outside the clusters to, by name, as `lo0.frequency`. |
| `convert_to_schedule(program, options, device)` | The `Schedule` of gates a program is, run `repetitions` times. The `device` is for a `durationof` or a `stretch` of gates. |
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
| `loop_strategy` | `LoopStrategy::unrolled` writes every `for` out, pass after pass; left out, one the instrument can loop over is a loop. |

An array of several dimensions is an `Input` of its values, row by row, and its dimensions:
`Input(std::vector<double>{7, 1, 2, 7}, {2, 2})`.

```cpp
#include <iostream>

#include <qrace_control.hpp>

int main() {
    const auto device = qrace::control::DeviceConfig::from_file("device.json");
    const auto hardware = qrace::control::HardwareConfig::from_file("hardware.json");
    qrace::control::CompileOptions options;
    options.inputs = {{"theta", 1.5708}};

    const auto compiled = qrace::control::compile(R"(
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
| `stop_run()` | Nothing. Stops the run from another thread: see [Stopping a run](./qblox-compiler.md#stopping-a-run). |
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

## Schedules

A schedule is built from [operations](./schedule.md), which have the names and units of qblox-scheduler. What
may be left out of a call is in a struct that is its last argument, such as `MeasureOptions`.

| C++ | Gives |
| --- | --- |
| `Operation::x(qubit)`, `Operation::square_pulse(amplitude, duration, port, options)`, ... | An `Operation`. A gate takes `DeviceOverrides` too, as `{{"amp180", 0.2}}`. |
| `ScheduleBuilder(options)` | A builder, with the `ScheduleOptions` `name`, `repetitions`, `clocks` and `duration`. |
| `add(operation, placement)`, `build()` | Places an operation, after the one before it if the `Placement` says nothing else; the `Schedule`. |
| `Operation::schedule(schedule)`, `loop`, `conditional` | A schedule as one operation, and control flow. |
| `compile_to_device(schedule, device)` | A `TimedSchedule`. |
| `compile_timed_schedule(timed, hardware)` | A `CompiledInstructions`, for `Cluster::run`. |
| `inspect_program(program, includes)` | The text of JSON of [what a program declares](./python.md#run-a-program), without converting it. |

`Schedule` and `TimedSchedule` have `from_file(path)`, `from_json(text)` and `to_json()`. `schedule.with_repetitions(n)` is a copy run `n` times.

```cpp
#include <iostream>

#include <qrace_control.hpp>

int main() {
    qrace::control::ScheduleBuilder builder;
    builder.add(qrace::control::Operation::reset({"q0"}));
    builder.add(qrace::control::Operation::x90("q0"));
    builder.add(qrace::control::Operation::measure({"q0"}));

    const auto device = qrace::control::DeviceConfig::from_file("device.json");
    const auto timed = qrace::control::compile_to_device(builder.build(), device);
    std::cout << timed.to_json() << "\n";
}
```

## Sequencers

Each sequencer may be [run on its own](./qblox-cluster.md) with Q1ASM that was written by hand. Slots count from 1
and sequencers from 0. A setting that has parts is taken and given as the text of JSON.

| C++ | Gives |
| --- | --- |
| `Sequence(program, waveforms, weights, acquisitions)` | A sequence, with maps by name of `Waveform{data, index}` and `AcquisitionSpec{num_bins, index}`. |
| `Sequence::from_file(path)`, `Sequence::from_json(text)` | A sequence read from one of `qblox-instruments`' sequence files. |
| `upload_sequence(slot, sequencer, sequence)`, `arm_sequencer`, `start_sequencer`, `stop_sequencer` | Control one sequencer. `start_all_sequencers`, `stop_all_sequencers` and `arm(instructions)` do as named. |
| `get_sequencer_status(slot, sequencer)`, `wait_for_sequencer(..., timeout)` | A `SequencerStatus`. |
| `get_acquisitions(slot, sequencer)` | Each `SequencerAcquisition` by name: `index`, the two scope paths and `bins`. `delete_acquisition_data` and `store_scope_acquisition` change what is kept. |
| `get_sequencer_config`, `get_scope_config`, `get_io_channel_config` and the three `update_...` | The configuration as JSON; a change is a JSON object of values by their JSON pointers. |
| `get_channel_map`, `set_channel_map`, and the two of `acquisition_channel_map` | A `ChannelMap`: `path0` and `path1`. |
| `get_module_parameter`, `set_module_parameter`, `set_reference_source`, `get_io_channel_scope_data`, `check_error_queue` | As named. |

## SPI racks

The [S4g and D5a modules](./spi-rack.md) of a rack are set over its serial port, with an `SpiRack(port, timeout)`,
which closes when it is destroyed. DACs count from 0.

| C++ | Gives |
| --- | --- |
| `add_spi_module(address, SpiModuleType::s4g)`, `get_modules()` | Takes a module into use, and lists them. |
| `set_current`, `get_current`, `set_voltage`, `get_voltage` | Amperes of an S4g, volts of a D5a. |
| `add_couplers(spi_config)`, `set_coupler_current`, `get_coupler_current` | The current of a [coupler](./spi-rack.md#couplers) by its name. |
| `set_span`, `get_span`, `get_stepsize` | The range of a DAC, as `Span::span_max_bi`. |
| `set_ramp(module, dac, {rate, max_step})`, `get_ramp`, `clear_ramp` | How fast a DAC goes to a value. |
| `stop_ramp()`, `is_ramping()` | For another thread, while a call ramps. |
| `set_dacs_zero`, `get_firmware_version`, `get_temperature`, `get_battery_voltages` | As named. |

## Outputs

| C++ | Gives |
| --- | --- |
| `compute_outputs(program, results, repetitions, options)` | Each [`output`](./openqasm.md) of a program by name: its `type`, `width`, `shape` and `values`, repetition by repetition. |
| `join_bits(results, register_name)` | The bits of a register as one number a repetition. |

## The twin

| C++ | Gives |
| --- | --- |
| `Chip`, `Wiring` | What the [twin](./twin.md) plays. Each has `from_file(path)`, for `.toml` too; `from_toml(text)`; and `to_json()`. |
| `Chip(transmons, resonators, couplers, options)`, `Wiring(lines)` | The same, [made of values](./twin.md): `Transmon`, `Resonator`, `Coupler`, and in `WiringLines` `Connector`, `Feedline`, `FluxLine`, `BiasLine` and `Crosstalk`. |
| `Twin(chip, wiring, options)` | A twin, which stops when it is destroyed. The `TwinOptions` are the name of the `cluster` in the wiring, the `port`, the `seed` of the noise, `modules`, a `ModuleType` by slot, `idn` and the `other_clusters` by name. |
| `cluster_address()`, `rack_addresses()`, `other_cluster_addresses()` | Where the cluster listens, and where each SPI rack and each further cluster does, by name. |

Keep the `Twin` for as long as clusters connect to it.

## Errors

What the library refuses, and what fails on an instrument, is an `Error`, which is a `std::runtime_error`. Its
`kind()` is an `ErrorKind`: `connection`, `timeout`, `protocol`, `instrument`, `unsupported`, `invalid_input`,
`stopped` or `internal_error`. A mistake in a program has the `line()` and the `column()` it is at, from 1, and for
many refusals a [`detail()`](./errors.md), the text of JSON that says what it is about.

```cpp
#include <iostream>

#include <qrace_control.hpp>

int main() {
    const auto device = qrace::control::DeviceConfig::from_file("device.json");
    const auto hardware = qrace::control::HardwareConfig::from_file("hardware.json");
    try {
        qrace::control::compile("qubit q;\nflip q;", device, hardware);
    } catch (const qrace::control::Error& error) {
        std::cout << "line " << error.line() << ": " << error.what() << "\n";
    }
}
```

An argument that is no value of its parameter, such as a negative number of repetitions or a text with a zero byte
in it, is a `std::invalid_argument`. A file that cannot be read is a `std::runtime_error` that is no `Error`.
