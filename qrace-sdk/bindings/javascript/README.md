# qrace for JavaScript and TypeScript

Quantum circuits as OpenQASM 3 programs: built with Qiskit's names, drawn, and simulated in Node, with no Python.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

```js
import { QuantumCircuit, simulate } from 'qrace';

const circuit = new QuantumCircuit(2, 2);
circuit.h(0);
circuit.cx(0, 1);
circuit.measure([0, 1], [0, 1]);
console.log(circuit.draw());

const result = await simulate(circuit, { shots: 1000 });
console.log(result.getCounts());
```

It needs Node 22 or later, on Linux with glibc 2.34 or later (x86_64 or arm64) or on macOS (arm64).
[The reference](https://qrace-org.github.io/qrace/latest/sdk/reference/javascript.html) has the rest.
