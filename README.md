# <img src="docs/src/logo.svg" width="40" align="absmiddle" alt=""> qrace

Software for running a quantum computer, from a circuit in your program to the pulses on the chip and back to the counts.

![The parts of qrace and what they say to each other](docs/src/drawings/system.svg)

| Part | What it is |
| --- | --- |
| [`qrace-sdk`](./qrace-sdk) | A library to build, draw, simulate and send quantum circuits, and the command `qrace` |
| [`qrace-control`](./qrace-control) | A library that plays circuits on Qblox instruments, or on `qrace-twin`, a simulated chip |
| [`qrace-tuner`](./qrace-tuner) | A library that calibrates a chip |
| [`qrace-backend`](./qrace-backend) | A server that takes circuits as jobs and runs them |
| [`qrace-cloud`](./qrace-cloud) | A server that puts many chips behind one interface, to which people send jobs over the internet |

The libraries work in Python, JavaScript and TypeScript, Java, C#, C++, Go, R, Swift, Dart, Ruby, Rust and C.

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

- [Installing](./docs/src/installing.md)
- [How it works together](./docs/src/how-it-works.md), with drawings
- [A quantum computer on your laptop](./docs/src/tutorial.md), a tutorial through all of it
- [A chip for others to use](./qrace-cloud/docs/getting-started.md), a tutorial of the cloud
- [What each language can do](./docs/src/languages.md)
- [Moving from tergite-backend](./docs/src/moving-from-tergite-backend.md)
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
