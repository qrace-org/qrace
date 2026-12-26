# alqontrol for JavaScript and TypeScript

Quantum circuits as OpenQASM 3 programs: built with Qiskit's names, drawn, and simulated in Node, with no Python.

> `@placeholder/alqontrol` stands for the name of the package, which is not chosen yet. Nothing is published.

```js
import { QuantumCircuit, simulate } from '@placeholder/alqontrol';

const circuit = new QuantumCircuit(2, 2);
circuit.h(0);
circuit.cx(0, 1);
circuit.measure([0, 1], [0, 1]);
console.log(circuit.draw());

const result = await simulate(circuit, { shots: 1000 });
console.log(result.getCounts());
```

It needs Node 22 or later, on Linux with glibc 2.35 or later (x86_64 or arm64) or on macOS (arm64).
