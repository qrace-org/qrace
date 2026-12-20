# rfqontrol-tuner

A native library that tunes up a chip of transmons and tunable couplers: it measures, fits and keeps what it
finds, node by node, until the device is calibrated.

It is written in Rust and exposes a C ABI, so it can be used from Python, Go, or any language that can call C.
No Python is needed at runtime. Its calibration nodes are OpenQASM 3 programs with OpenPulse calibrations, run
through rfqontrol, and its analysis is in Rust. It replaces
`tergite-tuner`, which does the same in Python on `qblox-scheduler`.

## Status

Prototype 10: it tunes each qubit through its DRAG pulses and its readout, and characterises it, through
rfqontrol, from rough values, finds where each coupler crosses its qubits as the SPI rack ramps its
current, and tunes a coupler's CZ through its local phases, with `cz_rb` to benchmark it, which the twin is
too slow to run: its resonator, its frequencies, its pi pulses and DRAG coefficients from 0 to
1 and from 1 to 2, the readouts that tell 0 from 1 and 0, 1 and 2 apart, its T1, T2 and T2 echo, and the
fidelity of its gates by randomized and purity benchmarking, with tergite-tuner's nodes. A caller adds its own
nodes and changes the graph. It is tested on four chips of rfqontrol's twin. A C program can tune a chip,
and the device file it gives runs the calibrated gates through rfqontrol and measures each qubit as a bit.

## Documentation

- [Design](./DESIGN.md): what the library does and how its parts fit.
- [Roadmap](./ROADMAP.md): the prototypes still to be built.
- [Changelog](./CHANGELOG.md): what changed in each release.
- [Contributing](./CONTRIBUTING.md): how the code is written and released.

## License

[Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0). See the `LICENSE` file.
