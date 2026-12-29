# qrace-control

A library that turns an OpenQASM 3 program into pulses, has the instruments play them, and returns the results. For Qblox
hardware it does the work of `qblox-scheduler`, `qblox-instruments` and `spirack` together.

![The parts of qrace-control](docs/src/drawings/control.svg)

It is written in Rust with a C interface, and has packages for Python, JavaScript and TypeScript, Java, C#, C++, Go, R,
Swift, Dart and Ruby. With it comes [`qrace-twin`](./docs/src/reference/twin.md), a simulated chip behind emulated
instruments, so a program runs without any hardware.

It has been tested on emulated instruments only. [The roadmap](../ROADMAP.md) begins with real ones.

## Documentation

- [Design](./docs/src/design.md): what the library does and how its parts fit
- [The reference](./docs/src/reference): the language it reads, its configurations, and each language's package
- [How to contribute](./CONTRIBUTING.md)

It is a part of [qrace](../README.md), under the [Apache License 2.0](./LICENSE).
