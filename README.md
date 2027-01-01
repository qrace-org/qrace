# <img src="docs/src/logo.svg" width="40" align="absmiddle" alt=""> qrace

[![Tests](https://github.com/qrace-org/qrace/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/qrace-org/qrace/actions/workflows/tests.yml?query=branch%3Amain)
[![PyPI](https://img.shields.io/pypi/v/qrace)](https://pypi.org/project/qrace/)
[![crates.io](https://img.shields.io/crates/v/qrace)](https://crates.io/crates/qrace)
[![License](https://img.shields.io/github/license/qrace-org/qrace)](./LICENSE)

Software for running a quantum computer, from a circuit in your program to the pulses on the chip and back to the counts. The name is
read */kreɪs/*, and rhymes with "grace".

![The parts of qrace and what they say to each other](docs/src/drawings/system.svg)

| Part | What it is |
| --- | --- |
| [`qrace-sdk`](./qrace-sdk) | A library to build, draw, simulate and send quantum circuits, and the command `qrace` |
| [`qrace-control`](./qrace-control) | A library that plays circuits on Qblox instruments, or on `qrace-twin`, a digital twin of the instruments and the chip |
| [`qrace-tuner`](./qrace-tuner) | A library that calibrates a chip |

The libraries work in Python, JavaScript and TypeScript, Java, C#, C++, Go, R, Swift, Dart, Ruby, Rust and C. Go and Swift have
repositories of their own, with their documentation and examples: [qrace-go](https://github.com/qrace-org/qrace-go) and
[qrace-swift](https://github.com/qrace-org/qrace-swift).

To share a quantum computer with others, there is the application [qrace-cloud](https://github.com/qrace-org/qrace-cloud), which is made with them:
web pages, accounts and bookings, and a runner beside each chip.

```python
from qrace import QuantumCircuit, simulate

circuit = QuantumCircuit(2)
circuit.h(0)
circuit.cx(0, 1)
circuit.measure_all()

print(circuit.draw())
print(simulate(circuit, shots=1000).get_counts())
```

```bash
pip install "qrace[all]"
```

You need no quantum computer to try it: [the tutorial](./docs/src/tutorial.md) runs all of it on one computer, with a
simulated chip.

## Documentation

It is all on [qrace-org.github.io/qrace](https://qrace-org.github.io/qrace/latest/). Start here:

- [Installing](./docs/src/installing.md)
- [How it works together](./docs/src/how-it-works.md), with drawings
- [Tutorial](./docs/src/tutorial.md): circuits, pulses and calibration on a simulated chip, on your own computer
- [What each language can do](./docs/src/languages.md)
- [The roadmap](./ROADMAP.md) and [the changelog](./CHANGELOG.md)
- [How to contribute](./CONTRIBUTING.md)

## Credits and licence

qrace is made by [Chalmers Next Labs AB](https://chalmersnextlabs.se) and builds on
[the work of many others](./CREDITS.md). It is under the [Apache License 2.0](./LICENSE). Write to
contact@quantum.chalmersnextlabs.se.

It was sponsored by the [Knut and Alice Wallenberg Foundation](https://kaw.wallenberg.org/en) under the
[Wallenberg Center for Quantum Technology (WACQT)](https://www.chalmers.se/en/centres/wacqt/) at
[Chalmers University of Technology](https://www.chalmers.se), by the
[Nordic e-Infrastructure Collaboration (NeIC)](https://neic.no) and [NordForsk](https://www.nordforsk.org/sv) under the
[NordIQuEst](https://neic.no/nordiquest/) project, and by the European Union's
[Horizon Europe](https://research-and-innovation.ec.europa.eu/funding/funding-opportunities/funding-programmes-and-open-calls/horizon-europe_en)
under the [OpenSuperQ](https://cordis.europa.eu/project/id/820363) and [OpenSuperQPlus](https://opensuperqplus.eu/)
projects.
