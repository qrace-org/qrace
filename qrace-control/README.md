# qrace-control

A library that turns an OpenQASM 3 program into pulses, has the instruments play them, and returns the results. For Qblox
hardware it does the work of `qblox-scheduler`, `qblox-instruments` and `spirack` together.

![The parts of qrace-control](docs/src/drawings/control.svg)

It is written in Rust with a C interface, and has packages for Python, JavaScript and TypeScript, Java, C#, C++, Go, R,
Swift, Dart and Ruby. With it comes [`qrace-twin`](./docs/src/reference/twin.md), a digital twin of the
whole setup: the Qblox clusters, the SPI racks, the wiring and the chip.
A program runs on it without any hardware.

## Getting started

[Install](../docs/src/installing.md) the package of your language, then follow its page in
[the reference](./docs/src/reference).

## Documentation

- [Design](./docs/src/design.md): what the library does and how its parts fit
- [The reference](./docs/src/reference): the language it reads, its configurations, and each language's package
- [How to contribute](./CONTRIBUTING.md)

It is a part of [qrace](../README.md), under the [Apache License 2.0](./LICENSE).
