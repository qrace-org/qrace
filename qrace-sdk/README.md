# alqontrol

A native library for quantum circuits: it builds them, draws them and simulates them, and what it builds is an
[OpenQASM 3](https://openqasm.com) program.

It is written in Rust and is to expose a C ABI, so that it can be used from JavaScript, Java, C#, Python, or any
language that can call C. No Python is needed at runtime. Its names are [Qiskit](https://www.ibm.com/quantum/qiskit)'s
wherever Qiskit has one, so what is known from there carries over. A circuit runs on hardware through
[rfqontrol](https://github.com/chalmersnextlabs/rfqontrol), which takes the OpenQASM 3 it is.

## Status

The first prototype works, in Rust and in a terminal: a circuit is built or read from OpenQASM 3, drawn as
text and simulated. Other languages, noise and fitting a circuit to a device are on the
[roadmap](./docs/src/roadmap.md).

```bash
cargo run -p alqontrol-cli -- draw examples/bell.qasm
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
cargo run -p alqontrol-cli -- run examples/bell.qasm --shots 1000
```

```text
1000 shots, seed 7310009167461101624
00  503  ████████████████████████████████████████
11  497  ████████████████████████████████████████
```

Until rfqontrol's crates are pinned to a commit, building needs a checkout of rfqontrol beside this one.

## Documentation

- [Getting started](./docs/src/getting-started.md): a Bell pair from a terminal and from Rust.
- [Design](./docs/src/design.md): what the library does and how its parts fit.
- [Roadmap](./docs/src/roadmap.md): the prototypes still to be built.
- [Changelog](./CHANGELOG.md): what changed in each release.
- [Contributing](./CONTRIBUTING.md): how the code is written.

## License

[Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0). See the `LICENSE` file.
