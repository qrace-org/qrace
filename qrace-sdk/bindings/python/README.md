# qrace for Python

Quantum circuits on OpenQASM 3: built with Qiskit's names, drawn, simulated and fitted to a device, in Python 3.10 or
later. It needs no other package.

> Nothing is published yet: build the wheel here.

```python
from qrace import QuantumCircuit, simulate

circuit = QuantumCircuit(2).h(0).cx(0, 1).measure_all()
print(circuit.draw())
print(simulate(circuit, shots=1000).get_counts())
```

It runs on Linux with glibc 2.34 or later (x86_64 or arm64), and on macOS (arm64).
[The documentation](https://qrace-org.github.io/qrace/) has the rest.

How to build and test it is in [the repository](https://github.com/qrace-org/qrace).
