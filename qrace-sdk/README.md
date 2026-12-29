# qrace

A native library for quantum circuits: it builds them, draws them, simulates them, fits them to a device and sends them
to one, and what it builds is an [OpenQASM 3](https://openqasm.com) program.

It is written in Rust and exposes a C ABI, so that it can be used from JavaScript, Java, C#, C++, Swift, Python,
Ruby, Dart, R, Go, or any language that can call C. No Python is needed at runtime. Its names are
[Qiskit](https://www.ibm.com/quantum/qiskit)'s wherever Qiskit has one, so what is known from there carries
over. A circuit runs on hardware as a job: it is sent to a [Tergite](https://github.com/tergite) server, on the
internet or on the same computer, whose backend runs it with
[qrace-control](https://github.com/qrace-org/qrace/tree/main/qrace-control).

## Status

The first two prototypes work, in Rust, in C, in JavaScript, in C#, in Java, in C++, in Swift, in Python,
in Ruby, in Dart, in R, in Go and in a terminal: a circuit is built or read from OpenQASM 3 or 2, drawn as text, SVG or
LaTeX, and simulated, exactly or with noise, with what it measures and branches on. It is fitted to a device's gates and
couplings, sent to a [backend](./docs/src/running-on-a-backend.md) as a job, and what the device measures is counted as
a simulation is. The packages for JavaScript, C#, Java,
C++, Swift, Python, Ruby, Dart, R and Go are built from this repository and not published yet. What comes next is on the
[roadmap](./docs/src/roadmap.md).

```bash
cargo run -p qrace-sdk-cli -- draw examples/bell.qasm
```

```text
     ┌───┐     ┌─┐
q_0: ┤ H ├──■──┤M├───
     └───┘┌─┴─┐└╥┘┌─┐
q_1: ─────┤ X ├─╫─┤M├
          └───┘ ║ └╥┘
c: 2/═══════════╩══╩═
                0  1
```

```bash
cargo run -p qrace-sdk-cli -- run examples/bell.qasm --shots 1000 --seed 7
```

```text
1000 shots, seed 7
00  506  ████████████████████████████████████████
11  494  ███████████████████████████████████████
```

## Documentation

- [Getting started](./docs/src/getting-started.md): a Bell pair from a terminal and from Rust.
- [Tutorial](./docs/src/tutorial.md): five small programs, in any of the languages, that need no physics.
- [Running on a backend](./docs/src/running-on-a-backend.md): a circuit sent as a job, in every language.
- [Running on hardware](./docs/src/running-on-hardware.md): a circuit on a Qblox cluster or its twin.
- [C ABI](./docs/src/reference/c.md): the functions other languages call, with a Bell pair in C.
- [JavaScript and TypeScript](./docs/src/reference/javascript.md): the package for Node.
- [C#](./docs/src/reference/csharp.md): the package for .NET.
- [Java](./docs/src/reference/java.md): the package for the JVM.
- [C++](./docs/src/reference/cpp.md): the package for C++17.
- [Swift](./docs/src/reference/swift.md): the package for Swift 6.
- [Python](./docs/src/reference/python.md): the package for Python.
- [Ruby](./docs/src/reference/ruby.md): the package for Ruby.
- [Dart](./docs/src/reference/dart.md): the package for Dart.
- [R](./docs/src/reference/r.md): the package for R.
- [Go](./docs/src/reference/go.md): the package for Go.
- [Design](./docs/src/design.md): what the library does and how its parts fit.
- [Roadmap](./docs/src/roadmap.md): the prototypes still to be built.
- [Changelog](./CHANGELOG.md): what changed in each release.
- [Contributing](./CONTRIBUTING.md): how the code is written.

## License

[Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0). See the `LICENSE` file.
