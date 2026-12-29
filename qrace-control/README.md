# qrace-control

A native library that turns an OpenQASM 3 program into the instructions a radio frequency (RF) controller runs,
sends them, and returns the results.

It is written in Rust and exposes a C ABI, and has packages for Python, JavaScript and TypeScript, Java, C#, C++, Go,
R, Swift, Dart and Ruby. Any other language that can call C can use it too.
No Python is needed at runtime. For Qblox hardware it replaces `qblox-scheduler`, `qblox-instruments` and
`spirack` together.

## Status

Early prototype, not released. It compiles an OpenQASM 3 program of gates on one and two qubits, with the pulses
of its `cal` and `defcal` blocks, given a device configuration and a hardware configuration, for a Qblox cluster,
runs it and returns its bits, and it sets the
currents and voltages of a Qblox SPI rack, from Rust, C and the ten languages above. Both are tested against
emulators only. See the [roadmap](./docs/src/roadmap.md) for what comes next.

## Documentation

- [Design](./docs/src/design.md): what the library does and how its parts fit.
- [Roadmap](./docs/src/roadmap.md): the prototypes still to be built.
- [Changelog](./CHANGELOG.md): what changed in each release.
- [Contributing](./CONTRIBUTING.md): how the code is written and released.

## License

[Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0). See the `LICENSE` file.
