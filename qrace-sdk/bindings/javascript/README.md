# alqontrol for JavaScript and TypeScript

Quantum circuits as OpenQASM 3 programs: built with Qiskit's names, drawn, and simulated in Node, with no Python.

> `@placeholder/alqontrol` stands for the name of the package, which is not chosen yet. Nothing is published.

```js
import { QuantumCircuit, simulate } from '@placeholder/alqontrol';

const circuit = new QuantumCircuit(2, 2);
circuit.h(0);
circuit.cx(0, 1);
circuit.measure([0, 1], [0, 1]);
console.log(await circuit.draw());

const result = await simulate(circuit, { shots: 1000 });
console.log(result.getCounts());
```

It needs Node 22 or later, on Linux with glibc 2.34 or later (x86_64 or arm64) or on macOS (arm64).

## In the repository

- `src/` is the package, written by hand in TypeScript.
- `generated/` is the layer below it, written by rfqontrol's generator from the C ABI. Do not edit it.
- `tests/` are the tests, `examples/` the examples.

`npm ci`, `npm run build` and `npm test` build and test it, with Rust and Node 24. `npm pack` makes a package for the
system it runs on, and `npm run test:package` installs one apart from the checkout and runs the example there.
