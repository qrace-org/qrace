# rfqontrol-tuner

A native library that tunes up a chip of transmons and tunable couplers: it measures, fits and keeps what it
finds, node by node, until the device is calibrated.

It is written in Rust and exposes a C ABI, so it can be used from Python, Go, or any language that can call C.
No Python is needed at runtime. Its calibration nodes are OpenQASM 3 programs with OpenPulse calibrations, run
through rfqontrol, and its analysis is in Rust. It replaces
`tergite-tuner`, which does the same in Python on `qblox-scheduler`.

## Status

Prototype 4: it tunes each qubit to a pi pulse through rfqontrol, from rough values: its resonator, its
frequency and the amplitude of its pi pulse, by `resonator_spectroscopy`, `qubit_01_spectroscopy`,
`rabi_oscillations` and `ramsey_correction`. It is tested on three chips of rfqontrol's twin. A C program
can tune a chip, and the device file it gives runs the calibrated gates through rfqontrol.

## Documentation

- [Design](./DESIGN.md): what the library does and how its parts fit.
- [Roadmap](./ROADMAP.md): the prototypes still to be built.
- [Changelog](./CHANGELOG.md): what changed in each release.
- [Contributing](./CONTRIBUTING.md): how the code is written and released.

## License

[Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0). See the `LICENSE` file.
