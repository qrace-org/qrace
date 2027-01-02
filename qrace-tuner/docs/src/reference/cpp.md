# C++

The package is in `bindings/cpp`, headers for C++17 or later. It is written by hand over a low layer that qrace-control's
generator makes from the [C ABI](c-abi.md), and does what [the session](session.md) does in Rust.

```cpp
#include <iostream>

#include <qrace_control/twin.hpp>
#include <qrace_tuner.hpp>

int main() {
    qrace::control::TwinOptions twin_options;
    twin_options.cluster = "cluster0";
    const qrace::control::Twin twin(
        qrace::control::Chip::from_file("chip.toml"), qrace::control::Wiring::from_file("wiring.toml"), twin_options);

    qrace::tuner::SessionOptions options;
    options.node_config = qrace::tuner::NodeConfig::from_file("node_config.toml");
    qrace::tuner::Session session(
        {"q06"},
        qrace::tuner::DeviceConfig::from_file("device_config.toml"),
        qrace::tuner::HardwareConfig::from_file("hardware.json"),
        {{"cluster0", twin.cluster_address()}},
        options);

    for (const auto& run : session.tune("rabi_oscillations")) {
        for (const auto& [name, fit] : run.fits.at("q06")) {
            std::cout << run.node << ": " << name << " = " << fit.value << "\n";
        }
    }
    std::cout << session.device_file();  // the calibrated gates, for qrace-control
}
```

The files are in `crates/tuner/tests/chips/two_transmons`. The twin is that of qrace-control's C++ package. With real
instruments, leave it out and give the session the address of each cluster: `{{"cluster0", "192.168.0.2"}}`.

`qrace_tuner.hpp` has everything. All names below are in the namespace `qrace::tuner`. What is in its `detail`
and `generated` is not for a program to use, and may change.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build the package from a checkout, use a Rust toolchain:

```sh
bindings/cpp/scripts/build-package.sh
```

It says which archive it made: a folder with the headers in `include`, the library in `lib`, and the file of pkg-config
in `lib/pkgconfig`. Unpack it where you like, in a path without a space, and compile a program with it:

```sh
export PKG_CONFIG_PATH=<folder>/lib/pkgconfig
c++ -std=c++17 tune.cpp $(pkg-config --cflags --libs qrace-tuner) -o tune
```

The program above uses the twin too. For it, unpack qrace-control's package as well, add its `lib/pkgconfig` to
`PKG_CONFIG_PATH` after a `:`, and ask pkg-config for `qrace-tuner qrace-twin`.

It is built for Linux (x86_64 or arm64) and macOS (arm64).

## Open a session

`Session(qubits, device_config, hardware_config, clusters, options)` connects to each cluster, by its name in the
hardware configuration. The connections close when it is destroyed.

`DeviceConfig`, `NodeConfig`, `HardwareConfig`, `SpiConfig`, `Limits` and `DeviceState` each have `from_file(path)`,
read by the end of its name, `from_json(text)` and `to_json()`. The hardware configuration also reads YAML, with
`from_yaml(text)`, and the others TOML, with `from_toml(text)`.

The `SessionOptions` may each be left out:

| Option | What it is |
| --- | --- |
| `node_config` | How each node is run, where its defaults do not do. |
| `couplers`, `spi_config`, `spi_port` | The couplers to tune, the DAC that biases each, and the port of the SPI rack: a serial port, or `socket://HOST:PORT`. |
| `start` | The `DeviceState` of an earlier session, to start from. |
| `output` | The folder to write what is measured and found to. |
| `timeout` | How long a cluster may take to answer, and to run a program beyond how long it plays: 60 seconds if left out. |
| `depends_on` | The nodes that each node named here runs after, in place of its own. |
| `limits` | [How far the session may go](session.md#limits). |

## Tune

Every call waits until it is done.

| C++ | Does |
| --- | --- |
| `tune(target, on_progress)` | Runs a node and those it depends on, for each element that is not calibrated for them yet. Gives a `NodeRun` for each that ran, in order. |
| `run_nodes(nodes, on_progress)` | Runs nodes in the order given, whatever they depend on. |
| `run_node(node)` | Runs one node, calibrated or not, and gives its `NodeRun`. |
| `stop()` | Asks a tune to stop before its next node, and a coupler's node before its next current. Any thread may call it, and `on_progress`. The tune then throws an `Error` of the kind `stopped`. |
| `device_state()` | Gives what was found so far, to save with `to_json()` or start a later session from. `to_calibration_seed()` writes it as the seed file that qrace-runner starts from. |
| `device_file()` | Gives the calibrated gates as OpenPulse, for a program of qrace-control to include as `device.inc`. |

`on_progress` is a function told as each node starts and as it ends. Its `Progress` has the `node`, its `elements` and,
once it has run, a pointer to its `run`, which is null as it starts. An exception it throws stops the tune, once the node
that was told of last has run, and reaches the caller of `tune`.

A `NodeRun` has the `node`, its `dataset`, the `fits` of each element it calibrated, and in `failures` an `Error` for
each it did not. A `Fit` is a `value` and its standard `error`, if the fit gives one. A `Dataset` has its `axes` and
`variables` by name. The `values` of a `Variable` are real or, for I and Q, complex, the last axis varying fastest;
`shape` is the length of each axis.

## Without an instrument

`read_dataset(folder)` reads a dataset that a session with an `output` recorded, and
`analyse(node, folder, element)` finds in it what the node would. This reads one of the repository, run from
`qrace-tuner/crates/tuner/tests/chips/two_transmons`:

```cpp
#include <iostream>

#include <qrace_tuner.hpp>

int main() {
    const std::string folder = "../../data/resonator_spectroscopy/20240904-151511-375";
    const auto fits = qrace::tuner::analyse("resonator_spectroscopy", folder, "q06");
    std::cout << fits.at("frequency").value << "\n";
}
```

## Errors

What the library refuses, and what fails on an instrument, is an `Error`: `what()` says why, and `kind()` which
`ErrorKind` it is, as `connection`, `timeout`, `invalid_input` or `analysis_failed`. A file that cannot be read is a
`std::runtime_error`, and a name of a file that says no format is a `std::invalid_argument`.
