# rfqontrol-tuner

A native library that tunes up a chip of transmons and tunable couplers: it measures, fits and keeps what it
finds, node by node, until the device is calibrated.

It is written in Rust and exposes a C ABI, so it can be used from Python, Go, or any language that can call C.
No Python is needed at runtime. Its calibration nodes are OpenQASM 3 programs with OpenPulse calibrations, run
through rfqontrol, and its analysis is in Rust. It replaces
`tergite-tuner`, which does the same in Python on `qblox-scheduler`.

## Status

Prototype 2: it measures each qubit's resonator through rfqontrol, finds its dip, and stores its frequency.
One node, `resonator_spectroscopy`, is built.

## Documentation

- [Design](./DESIGN.md): what the library does and how its parts fit.
- [Roadmap](./ROADMAP.md): the prototypes still to be built.
- [Changelog](./CHANGELOG.md): what changed in each release.
- [Contributing](./CONTRIBUTING.md): how the code is written and released.

## License

[Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0). See the `LICENSE` file.
