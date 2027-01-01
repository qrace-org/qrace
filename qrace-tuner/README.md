# qrace-tuner

A library that calibrates a chip of transmons and tunable couplers. Step by step it measures, fits and keeps what it finds,
from rough values to a CZ gate. It does the work of `tergite-tuner`, without Python.

![A session of qrace-tuner](docs/src/drawings/tuner.svg)

It is written in Rust with a C interface, and has packages for Python, JavaScript and TypeScript, Java, C#, C++, Go, R,
Swift, Dart and Ruby. Its steps, called nodes, are OpenQASM 3 programs that [`qrace-control`](../qrace-control) plays. You
can add your own and change their order.

## Getting started

[Install](../docs/src/installing.md) the package of your language, then follow [A session](./docs/src/reference/session.md),
or the page of the language in [the reference](./docs/src/reference). No instrument is needed: it
works on [the twin](../qrace-control/docs/src/reference/twin.md) too.

## Documentation

- [Design](./docs/src/design.md): what the library does and how its parts fit
- [A session](./docs/src/reference/session.md): how to calibrate a chip
- [The nodes](./docs/src/design.md#the-nodes): what each measures, and how it fails
- [A minimal backend](./examples/minimal-backend/README.md) in each of ten languages, which calibrates a chip and runs the
  programs sent to it
- [How to contribute](./CONTRIBUTING.md)

It is a part of [qrace](../README.md), under the [Apache License 2.0](./LICENSE).
