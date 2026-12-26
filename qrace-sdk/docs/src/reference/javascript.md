# JavaScript and TypeScript

The package builds, draws and simulates circuits in Node, from JavaScript or TypeScript. Its names are Qiskit's in
JavaScript's casing: `measure_all` is `measureAll`.

> `@placeholder/alqontrol` stands for the name of the package, which is not chosen yet. Nothing is published.

```js
import { QuantumCircuit, simulate } from '@placeholder/alqontrol';

const circuit = new QuantumCircuit(2, 2);
circuit.h(0);
circuit.cx(0, 1);
circuit.measure([0, 1], [0, 1]);
console.log(circuit.draw());

const result = await simulate(circuit, { shots: 1000 });
for (const [bits, count] of result.getCounts()) {
  console.log(`${bits}: ${count}`);
}

console.log(circuit.toQasm());
```

It needs Node 22 or later, on Linux with glibc 2.34 or later (x86_64 or arm64), as Ubuntu 22.04 has, or on macOS
(arm64). `require` works as `import` does.

Until it is published, a package is made from the repository, for the system it is made on, with Rust and Node 24:

```bash
cd bindings/javascript
npm ci
npm run build
npm pack
```

`npm install` with the path of the `.tgz` file that gives puts it in a project. The program above is
`bindings/javascript/examples/bell.mjs`.

## What gives a promise

`simulate` and `getStatevector` may take long, so each gives a promise and runs on another thread: a server goes on
answering meanwhile. Everything else gives its result at once.

A circuit is simulated as it is when the function is called. It may be added to, or closed, before the
promise is kept.

## Circuits

[Circuits](circuit.md) says what each method does. In JavaScript they are:

| | |
|---|---|
| `new QuantumCircuit(numQubits, numClbits)` | Each is 0 if left out |
| `QuantumCircuit.fromQasm(text)`, `QuantumCircuit.fromQasmFile(path)` | The circuit a program is |
| `h`, `x`, `y`, `z`, `s`, `sdg`, `t`, `tdg`, `sx`, `id`, `p`, `rx`, `ry`, `rz`, `u`, `cx`, `cy`, `cz`, `ch`, `cp`, `crx`, `cry`, `crz`, `cu`, `swap`, `ccx`, `cswap` | The gates, with [Qiskit's order of arguments](circuit.md#gates): `rz(phi, qubit)` |
| `append(name, params, qubits)` | A gate by its name |
| `measure(qubits, clbits)` | A qubit into a bit, or a list of qubits into a list of bits |
| `measureAll()`, `reset(qubit)` | |
| `barrier(...qubits)` | `barrier(0, 1)`, or `barrier()` for all of them |
| `delay(duration, qubits, unit)` | A qubit or a list of them, and `'ns'`, `'us'`, `'ms'` or `'s'` |
| `addQuantumRegister(size, name)`, `addClassicalRegister(size, name)` | |
| `numQubits`, `numClbits`, `qregs`, `cregs`, `parameters` | Properties, as they are in Qiskit |
| `assignParameters({ theta: 0.5 })` | A new circuit |
| `copy()`, `depth()`, `size()`, `toQasm()` | |
| `countOps()` | A `Map` of names to numbers |
| `draw()`, `draw('text', { fold })`, `draw('svg', { fold, scale, theme })` | The circuit as [text or SVG](drawing.md). A theme is `'light'` or `'dark'`, and a `fold` of -1 is none |

`formatQasm(text)` formats a program, and `convertQasm2(text)` writes an OpenQASM 2 program as OpenQASM 3.

## Simulating

```js
const noise = { depolarizing: 0.001, relaxation: { t1: 50e-6, t2: 70e-6, gateSeconds: 20e-9 } };
const result = await simulate(circuit, { shots: 1000, seed: 7, noise });
const counts = result.getCounts();
counts.get('00');
```

| Option | |
|---|---|
| `shots` | How many times the circuit is run: 1024 if left out |
| `seed` | What the random numbers start from: a whole number, and a `bigint` past 2⁵³. `result.seed` is the one a run had, as a `bigint` |
| `maxQubits` | The most qubits a circuit may have: 28 if left out |
| `noise` | A [noise model](simulator.md#noise): `bitFlip`, `phaseFlip`, `depolarizing`, `depolarizingTwoQubit`, `readout0As1`, `readout1As0`, `relaxation` |

Counts are a `Map`, in the order of their keys. An object would not keep it: JavaScript puts a key such as `11`
before `00`. `Object.fromEntries(counts)` is an object to write as JSON.

`drawHistogramSvg(counts, { scale, theme })` draws counts as an SVG chart: those of a simulation, or any `Map` of
the same shape.

## States and observables

```js
import { getStatevector, SparsePauliOp } from '@placeholder/alqontrol';

using state = await getStatevector(circuit);
using observable = SparsePauliOp.fromList([['ZZ', 1], ['XX', 0.5]]);
state.expectationValue(observable);
```

| | |
|---|---|
| `getStatevector(circuit)` | The [state](observables.md#from-a-state) a circuit that measures nothing leaves |
| `state.probabilities()` | A `Float64Array`, for a state of any size. It is copied at once: one of 25 qubits takes seconds |
| `state.amplitudes()`, `state.amplitude(index)` | An array of `{ re, im }`, for 20 qubits at most, and one of them, for a state of any size |
| `state.probabilitiesDict()` | A `Map` of the values that can be measured, for 20 qubits at most |
| `state.expectationValue(observable)`, `getExpectationValueOfCounts(counts, observable)` | What an observable is expected to measure |

## Errors

What the library refuses is thrown as an `AlqontrolError`:

```js
import { AlqontrolError } from '@placeholder/alqontrol';

try {
  QuantumCircuit.fromQasm('qubit q;\nh q');
} catch (error) {
  if (error instanceof AlqontrolError) {
    console.log(`${error.line}:${error.column}: ${error.message}`);
  }
}
```

`line` and `column` are where in a program the mistake is, from 1, and 0 if it is in none. `kind` is
`'invalid input'`, `'unsupported'` or `'internal error'`, a fault of alqontrol's own.

An argument of another type is refused too, by its name, and nothing is made into a number: `{ shots: '10' }` is an
error, and not 10 shots. Options, noise and the values of parameters are plain objects, and a name they do not have is
refused.

## Memory

The library keeps circuits, states and observables outside JavaScript's own memory. Each is freed some time after
nothing uses it, so a program need not close any.

A state of many qubits is worth closing, with `using` or `close()`: one of 20 qubits takes 16 MiB, and the garbage
collector does not see how much memory it holds, so it may be in no hurry. `using` needs TypeScript, or Node 24.
