# alqontrol for Python

Quantum circuits on OpenQASM 3: built with Qiskit's names, drawn, simulated and fitted to a device, in Python 3.10 or
later. It needs no other package.

> Nothing is published yet: build the wheel here.

```python
from alqontrol import QuantumCircuit, simulate

circuit = QuantumCircuit(2).h(0).cx(0, 1).measure_all()
print(circuit.draw())
print(simulate(circuit, shots=1000).get_counts())
```

It runs on Linux with glibc 2.34 or later (x86_64 or arm64), and on macOS (arm64). The reference,
`docs/src/reference/python.md`, has the rest.

| Folder | What it is |
| --- | --- |
| `src/`, `examples/` | The package, written by hand over the low layer |
| `generated/` | The low layer, from rfqontrol's wrapper generator. Do not edit it: change the C ABI, or the generator |
| `src/alqontrol/_native/` | The library, built by `scripts/build-library.sh` |

Build and test it here, with Rust and [uv](https://docs.astral.sh/uv/):

```sh
scripts/test.sh
scripts/test-package.sh
scripts/test-on-twin.sh
```
