# qrace-tuner for C++

Superconducting qubits tuned up through qrace-control, in C++17, with no Python: on real instruments, or on the twin of
[qrace-control's own package](../../../qrace-control/bindings/cpp/README.md).

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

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

The files are in [`crates/tuner/tests/chips/two_transmons`](../../crates/tuner/tests/chips/two_transmons).
[The reference](../../docs/src/reference/cpp.md) has the rest.

| Folder | What it is |
| --- | --- |
| `include/` | The package, headers written by hand over the low layer |
| `generated/` | The low layer, from qrace-control's wrapper generator. Do not edit it: [CONTRIBUTING](../../CONTRIBUTING.md) says how it is made |
| `packages/` | The package put together with its library, by `scripts/build-package.sh` |

Build and test it with a Rust toolchain, a C++17 compiler and pkg-config. The tests build qrace-control's package too, for
its twin:

```sh
scripts/build-package.sh
scripts/test.sh
```
