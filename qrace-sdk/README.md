# alqontrol

A native library for quantum circuits: it builds them, draws them and simulates them, and what it builds is an
[OpenQASM 3](https://openqasm.com) program.

It is written in Rust and is to expose a C ABI, so that it can be used from JavaScript, Java, C#, Python, or any
language that can call C. No Python is needed at runtime. Its names are [Qiskit](https://www.ibm.com/quantum/qiskit)'s
wherever Qiskit has one, so what is known from there carries over. A circuit runs on hardware through
[rfqontrol](https://github.com/chalmersnextlabs/rfqontrol), which takes the OpenQASM 3 it is.

## Status

Not started: the repository holds the design, the roadmap and the rules the code follows. See the
[roadmap](./docs/src/roadmap.md) for what comes first.

## Documentation

- [Design](./docs/src/design.md): what the library does and how its parts fit.
- [Roadmap](./docs/src/roadmap.md): the prototypes still to be built.
- [Changelog](./CHANGELOG.md): what changed in each release.
- [Contributing](./CONTRIBUTING.md): how the code is written.

## License

[Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0). See the `LICENSE` file.
