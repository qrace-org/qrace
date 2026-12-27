# rfqontrol-tuner for C++

Superconducting qubits tuned up through rfqontrol, in C++17, with no Python: on real instruments, or on the twin of
[rfqontrol's own package](https://gitlab.quantum.chalmersnextlabs.se/ch-ahindura/rfqontrol).

> Nothing is published yet: build the package here.

```cpp
#include <iostream>

#include <rfqontrol/twin.hpp>
#include <rfqontrol_tuner.hpp>

int main() {
    rfqontrol::TwinOptions twin_options;
    twin_options.cluster = "cluster0";
    const rfqontrol::Twin twin(
        rfqontrol::Chip::from_file("chip.toml"), rfqontrol::Wiring::from_file("wiring.toml"), twin_options);

    rfqontrol_tuner::SessionOptions options;
    options.node_config = rfqontrol_tuner::NodeConfig::from_file("node_config.toml");
    rfqontrol_tuner::Session session(
        {"q06"},
        rfqontrol_tuner::DeviceConfig::from_file("device_config.toml"),
        rfqontrol_tuner::HardwareConfig::from_file("hardware.json"),
        {{"cluster0", twin.cluster_address()}},
        options);

    for (const auto& run : session.tune("rabi_oscillations")) {
        for (const auto& [name, fit] : run.fits.at("q06")) {
            std::cout << run.node << ": " << name << " = " << fit.value << "\n";
        }
    }
    std::cout << session.device_file();  // the calibrated gates, for rfqontrol
}
```

The files are in [`crates/tuner/tests/chips/two_transmons`](../../crates/tuner/tests/chips/two_transmons).
[The reference](../../docs/src/reference/cpp.md) has the rest.

| Folder | What it is |
| --- | --- |
| `include/` | The package, headers written by hand over the low layer |
| `generated/` | The low layer, from rfqontrol's wrapper generator. Do not edit it: [CONTRIBUTING](../../CONTRIBUTING.md) says how it is made |
| `packages/` | The package put together with its library, by `scripts/build-package.sh` |

Build and test it with a Rust toolchain, a C++17 compiler and pkg-config. The tests build rfqontrol's package too, for
its twin:

```sh
scripts/build-package.sh
scripts/test.sh
```
