# qrace-tuner

A native library that tunes up a chip of transmons and tunable couplers: it measures, fits and keeps what it
finds, node by node, until the device is calibrated.

It is written in Rust and exposes a C ABI, so it can be used from Python, Go, or any language that can call C.
No Python is needed at runtime. Its calibration nodes are OpenQASM 3 programs with OpenPulse calibrations, run
through qrace-control, and its analysis is in Rust. It replaces
`tergite-tuner`, which does the same in Python on `qblox-scheduler`.

## Status

Prototype 12: it tunes each qubit through its DRAG pulses and its readout, and characterises it, through
qrace-control, from rough values, finds where each coupler crosses its qubits as the SPI rack ramps its current,
and tunes a coupler's CZ through its local phases and benchmarks it: its resonator, its frequencies, its pi
pulses and DRAG coefficients from 0 to 1 and from 1 to 2, the readouts that tell 0 from 1 and 0, 1 and 2
apart, its T1, T2 and T2 echo, and the fidelity of its gates by randomized and purity benchmarking, with
tergite-tuner's nodes. A caller adds its own nodes and changes the graph. It is tested on four chips of
qrace-control's twin. A C program, a Python script and a Go program can tune a chip, and the device file it gives
runs the calibrated gates through qrace-control and measures each qubit as a bit. The coupler's slowest nodes
measure a part of their grid, and find what the whole grid finds in 21% to 54% fewer points.

## Other languages

[`bindings/python`](./bindings/python/README.md) is the Python package, `qrace_tuner`, and
[`bindings/go`](./bindings/go) the Go module: see [the reference](./docs/src/reference/wrappers.md).
There is a package too for [C++](./docs/src/reference/cpp.md), [C#](./docs/src/reference/csharp.md),
[Dart](./docs/src/reference/dart.md), [Java](./docs/src/reference/java.md),
[JavaScript and TypeScript](./docs/src/reference/javascript.md), [R](./docs/src/reference/r.md),
[Ruby](./docs/src/reference/ruby.md) and [Swift](./docs/src/reference/swift.md).

[`examples/minimal-backend`](./examples/minimal-backend/README.md) is a small quantum backend in
each of the ten languages: it calibrates a chip and runs OpenQASM 3 programs sent to it.

## Documentation

- [Design](./docs/src/design.md): what the library does and how its parts fit.
- [Roadmap](./docs/src/roadmap.md): the prototypes still to be built.
- [Changelog](./CHANGELOG.md): what changed in each release.
- [Contributing](./CONTRIBUTING.md): how the code is written and released.

## License

[Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0). See the `LICENSE` file.
