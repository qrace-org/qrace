# qrace-sdk

A library for quantum circuits. It builds them, draws them, simulates them, fits them to a device and sends them to a
backend as jobs. What it builds is an [OpenQASM 3](https://openqasm.com) program, and its names are
[Qiskit](https://www.ibm.com/quantum/qiskit)'s wherever Qiskit has one.

![The parts of qrace-sdk](docs/src/drawings/sdk.svg)

It is written in Rust with a C interface, and has [a package for each of ten languages](./docs/src/getting-started.md).
The [command `qrace`](./docs/src/reference/cli.md) is here too. From this folder:

```shell
cargo run -p qrace-sdk-cli -- draw examples/bell.qasm
cargo run -p qrace-sdk-cli -- run examples/bell.qasm --shots 1000 --seed 7
```

## Documentation

- [Getting started](./docs/src/getting-started.md): a first circuit from a terminal and in each language
- [Five small programs](./docs/src/tutorial.md), in any of the languages, that need no physics
- [Running on a backend](./docs/src/running-on-a-backend.md) and [on hardware](./docs/src/running-on-hardware.md)
- [Design](./docs/src/design.md), and [how to contribute](./CONTRIBUTING.md)

It is a part of [qrace](../README.md), under the [Apache License 2.0](./LICENSE).
