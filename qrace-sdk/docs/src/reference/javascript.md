# JavaScript and TypeScript

The package builds, draws and simulates circuits in Node, and fits them to a device, from JavaScript or TypeScript.
Its names are Qiskit's in JavaScript's casing: `measure_all` is `measureAll`.

> Every release has this package: [Installing](../../../../docs/src/installing.md) says how to get it.

```js
import { QuantumCircuit, simulate } from 'qrace';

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

It needs Node 22 or later, on Linux with glibc 2.34 or later (x86_64 or arm64), as RHEL 9 has, or on macOS
(arm64). `require` works as `import` does.

A package can be made from the repository too, for the system it is made on, with Rust and Node 24:

```bash
cd bindings/javascript
npm ci
npm run build
npm pack
```

`npm install` with the path of the `.tgz` file that gives puts it in a project. The program above is
`bindings/javascript/examples/bell.mjs`.

## What gives a promise

`simulate`, `getStatevector`, `getExpectationValue`, `estimateExpectationValue`, `getGradient` and `transpile` may take
long, and so may `evolve`, `measure` and `sampleCounts` of a state. Each gives a promise and runs on another thread: a
server goes on answering meanwhile. Everything else gives its result at once.

As many of them run at once as the computer has processors, or 4 if it has fewer, and the rest wait their turn. They
have threads of their own, so reading a file does not wait for them. A simulation cannot be stopped once it runs.

A circuit is taken as it is when the function is called. It may be added to, or closed, before the
promise is kept. An observable and a target may be closed too.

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
| `rx('2 * theta', 0)` | An angle is a number, or the text of an expression with [parameters in it](circuit.md#parameters) |
| `assignParameters({ theta: 0.5 })` | A new circuit |
| `compose(other, qubits, clbits)`, `inverse()`, `control(numCtrlQubits)`, `power(exponent)` | A new circuit, [made of others](circuit.md#circuits-of-circuits): `circuit.compose(other, [2, 0])`. One control is added if no number is given |
| `copy()`, `depth()`, `size()`, `toQasm()` | |
| `countOps()` | A `Map` of names to numbers |
| `instructions()` | [What the circuit does](evaluation.md#instructions), each gate, measurement and wait: its `name`, `params`, `qubits` and `clbits`, and for an `if_else` a `condition`, an `ifBlock` and an `elseBlock` |
| `draw()`, `draw('text', { fold })`, `draw('svg', { fold, width, scale, theme })`, `draw('latex', { fold })` | The circuit as [text, SVG or LaTeX](drawing.md). A theme is `'light'` or `'dark'`, and a `fold` of -1 is none. [A notebook](drawing.md#in-a-notebook) of Deno shows a circuit as SVG |

`formatQasm(text)` formats a program, and `convertQasm2(text)` writes an OpenQASM 2 program as OpenQASM 3.

## Simulating

```js
import { QuantumCircuit, simulate } from 'qrace';

const circuit = new QuantumCircuit(2);
circuit.h(0);
circuit.cx(0, 1);
circuit.measureAll();

const noise = { depolarizing: 0.001, relaxation: { t1: 50e-6, t2: 70e-6, gateSeconds: 20e-9 } };
const result = await simulate(circuit, { shots: 1000, seed: 7, noise });
console.log(result.getCounts().get('00'));
```

| Option | |
|---|---|
| `shots` | How many times the circuit is run: 1024 if left out |
| `seed` | What the random numbers start from: a whole number, and a `bigint` past 2⁵³. `result.seed` is the one a run had, as a `bigint` |
| `maxQubits` | The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out |
| `noise` | A [noise model](simulator.md#noise): `bitFlip`, `phaseFlip`, `depolarizing`, `depolarizingTwoQubit`, `depolarizingPair`, `readout0As1`, `readout1As0`, `relaxation`, `local` |
| `noise.local` | The [noise of some gates or qubits](simulator.md#noise-of-some-gates-or-qubits): a list of `{ gate: 'cx', qubits: [0, 1], noise }` |

Counts are a `Map`, in the order of their keys. An object would not keep it: JavaScript puts a key such as `11`
before `00`. `Object.fromEntries(counts)` is an object to write as JSON.

`drawHistogramSvg(counts, { scale, theme, shouldShowProbabilities })` draws counts as an [SVG chart](drawing.md#a-histogram-of-counts):
those of a simulation, or any `Map` of the same shape.
`drawHistogramOfRunsSvg(new Map([['ideal', ideal], ['noisy', noisy]]))` compares up to 4 runs, with the same options.

## States and observables

```js
import { getStatevector, QuantumCircuit, SparsePauliOp } from 'qrace';

const circuit = new QuantumCircuit(2);
circuit.h(0);
circuit.cx(0, 1);

const state = await getStatevector(circuit);
const observable = SparsePauliOp.fromList([['ZZ', 1], ['XX', 0.5]]);
console.log(state.probabilitiesDict());
console.log(state.expectationValue(observable));
```

| | |
|---|---|
| `getStatevector(circuit)` | The [state](observables.md#from-a-state) a circuit that measures nothing leaves |
| `Statevector.fromLabel(label)` | A [state](observables.md#from-a-label) with a letter a qubit, such as `+0` |
| `state.probabilities()` | A `Float64Array`, for a state of any size. It is copied at once: one of 27 qubits takes about a second |
| `state.amplitudes()`, `state.amplitude(index)` | An array of `{ re, im }`, for 20 qubits at most, and one of them, for a state of any size |
| `state.probabilitiesDict()` | A `Map` of the values that can be measured, for 20 qubits at most |
| `getExpectationValue(circuit, observable)` | What an observable is expected to measure of a circuit, with no state asked for: also of a [Clifford circuit](observables.md#from-a-circuit) on up to 10,000 qubits |
| `estimateExpectationValue(circuit, observable, options)` | What it is expected to measure [on noisy qubits](observables.md#on-noisy-qubits), or after what the circuit measures: the mean over the shots |
| `state.expectationValue(observable)`, `getExpectationValueOfCounts(counts, observable)` | What an observable is expected to measure |

### Gradients

`getGradient` gives how fast the value of an observable grows with each parameter, for an optimizer that goes downhill:

```js
import { getGradient, realAmplitudes, SparsePauliOp } from 'qrace';

const energy = SparsePauliOp.fromList([['ZZ', 1], ['XI', 0.5], ['IX', 0.5]]);
const ansatz = realAmplitudes(2, 'linear', 1);

const angles = {};
for (const name of ansatz.parameters) {
  angles[name] = 0.1;
}
for (let step = 0; step < 200; step++) {
  const gradient = await getGradient(ansatz, angles, energy);
  for (const [index, name] of ansatz.parameters.entries()) {
    angles[name] -= 0.2 * gradient[index];
  }
}
console.log(angles);
```

It is a `Float64Array` with a number a parameter, in the order of `circuit.parameters`. Every parameter is given a
value. [Gradients](observables.md#gradients) says which circuits have one.

## Ready-made circuits

[Ready-made circuits](algorithms.md) says what each is for. In JavaScript each is a function that gives a
`QuantumCircuit`:

```js
import {
  getStatevector,
  groverOperator,
  groverOracle,
  optimalNumIterations,
  QuantumCircuit,
} from 'qrace';

const step = groverOperator(groverOracle(['10110']));
const numSteps = optimalNumIterations(1, 5); // 1 value marked, of the 32 of 5 qubits

const start = new QuantumCircuit(5);
for (let qubit = 0; qubit < 5; qubit++) {
  start.h(qubit);
}
const state = await getStatevector(start.compose(step.power(numSteps)));
console.log(state.probabilitiesDict().get('10110'));
```

| | |
|---|---|
| `qft(numQubits)`, `phaseEstimation(numEvaluationQubits, unitary)` | |
| `groverOracle(markedStates)`, `groverOperator(oracle, statePreparation)` | The values are texts, as keys of counts. The search starts from every value alike if `statePreparation` is left out |
| `optimalNumIterations(numSolutions, numQubits)` | A number |
| `realAmplitudes(numQubits, entanglement, reps)`, `efficientSu2(numQubits, entanglement, reps)` | The entanglement is `'reverse_linear'`, as if left out, `'linear'`, `'circular'` or `'full'`. There are 3 `reps` if left out |
| `qaoaAnsatz(costOperator, reps)` | The cost is a `SparsePauliOp`. There is 1 of `reps` if left out |
| `adder(numStateQubits)`, `multiplier(numStateQubits)` | |
| `prepareState(amplitudes)` | An array of `{ re, im }`, as `state.amplitudes()` gives |

They are made at once, without a promise, and the largest hold a server up: a `multiplier` of 128 qubits a number
takes seconds. A large one may take gigabytes of memory too: a `qft` of 1,024 qubits does, and so do a
`phaseEstimation` and a `groverOperator` near the most they take.

## Fitting a circuit to a device

```js
import { QuantumCircuit, Target, transpile } from 'qrace';

const circuit = new QuantumCircuit(3);
circuit.h(0);
circuit.cx(0, 1);
circuit.cx(0, 2);
circuit.measureAll();

const target = new Target(3, [[0, 1], [1, 2]], ['rx', 'ry', 'rz', 'cz']);
const fitted = await transpile(circuit, target, { optimizationLevel: 3 });
console.log(fitted.circuit.toQasm());
console.log(fitted.initialLayout, fitted.finalLayout);
```

[Fitting a circuit to a device](transpiler.md) says what is done, and what is refused. In JavaScript it is:

| | |
|---|---|
| `new Target(numQubits, couplingMap, basisGates)` | A device of qubits numbered from 0 |
| `Target.fromDeviceConfig(text)` | The one a device configuration of qrace-control describes, in JSON or YAML |
| `target.qubits`, `target.couplingMap` | The numbers of its qubits, and the pairs of them a gate can be on |
| `transpile(circuit, target, options)` | An object of the `circuit`, on hardware qubits, its `initialLayout` and its `finalLayout` |

The options are `optimizationLevel`, from 0 to 3 and 2 if left out, `initialLayout`, a list of the target's qubits,
and `shouldResetQubits`, which is `true` if left out.

qrace-control [runs the fitted circuit](../running-on-hardware.md) and gives, for each bit, a 0 or a 1 for every
measurement into it, shot by shot. `getCountsOfShots` counts them under the keys a simulation has:

```js
import { getCountsOfShots, QuantumCircuit } from 'qrace';

const circuit = QuantumCircuit.fromQasm('bit[2] c; c[0] = measure $0; c[1] = measure $1;');
const measured = { 'c[0]': [0, 1, 1], 'c[1]': [0, 0, 1] };
console.log(getCountsOfShots(circuit, measured));
```

The circuit is the one that ran, that of `transpile`. The values of a bit are an array or a `Float64Array`.

## Running on a backend

A [backend](provider.md) is a quantum computer that takes circuits as jobs, through a server at any address:

```js,ignore
import { Provider, transpile } from 'qrace';

const backend = await new Provider('http://localhost:8012/api/v1', 'my-token').getBackend('sim_2q');
const fitted = await transpile(circuit, await backend.target());
const job = await backend.run(fitted.circuit, { shots: 1000 });
console.log((await job.result()).getCounts());
```

| | |
|---|---|
| `new Provider(url, token)` | The cloud, and a token from its page Tokens |
| `Provider.withKey(url, client, keyFile)` | [A runner itself](provider.md#straight-to-a-runner), with a private key it knows the public one of |
| `provider.forUser(user)` | The same runner for one of your own users |
| `provider.backends()`, `provider.getBackend(name)` | The backends it knows, or the one of a name |
| `provider.job(jobId)` | A job that was sent before |
| `provider.projects()`, `provider.requests()` | Each `Project` [with the time left](provider.md#projects-and-their-time), and each `Request`, with the answer |
| `provider.createTimeRequest(projectId, qpuSeconds, reason)` | Asks for more time, and gives the request's id |
| `backend.name`, `version`, `description`, `numQubits`, `isOnline`, `isSimulator` | What the server said of it |
| `backend.target()` | Its gates and couplings, asked of the server |
| `backend.run(circuits, { shots, measLevel, measReturn, projectId })` | Sends one circuit or several, as one `Job`, [measured](provider.md#shots-points-and-signals) as `measLevel`, `0`, `1` or `2`, and `measReturn`, `'single'` or `'avg'`, say. `projectId` is [the project](provider.md#projects-and-their-time) whose time it takes |
| `backend.bookingRules()` | A `BookingRules`, with lengths in seconds: [what a booking may be](provider.md#bookings) |
| `backend.bookings()`, `backend.myBookings()` | The bookings that have not ended, or your own, each a `Booking` |
| `backend.createBooking(startsAt, endsAt)`, `backend.changeBooking(bookingId, startsAt, endsAt)`, `backend.cancelBooking(bookingId)` | Books the backend and gives the booking's id, moves the booking, or cancels it. The times are `Date`s |
| `job.jobId`, `job.status()` | Its id, and how far it is: a `JobStatus`, of which `isFinalStatus(status)` says whether the job has ended |
| `job.wait({ timeout, signal })` | The `JobStatus` once it has ended, or `timeout` seconds are over |
| `job.result({ signal })` | Waits for its end, and gives a `JobResult` |
| `job.data({ signal })`, `job.saveData(path, { signal })` | Waits for its end, and gives [all that it measured](provider.md#the-data-of-a-job) as `JobData`, or saves it |
| `job.cancel()` | Asks the backend to cancel it |
| `result.shots`, `result.getCounts(circuit)` | How many times each circuit was run, and what one of them measured |
| `result.getMemory(circuit)` | The bits of each shot, in the order they were run |
| `result.getPoints(circuit)` | At measurement levels 1 and 0, the points of each measured bit, as `Complex` numbers `{ re, im }` |
| `JobData.read(path)` | The data of a job that `saveData` saved |
| `data.measurements` | Each `Measurement`: its `circuit`, `qubit`, `clbit`, `points()`, and the `frequency` and `start` of a signal |

An `AbortSignal` as `signal` ends a wait, and the job goes on. All that asks the server gives a promise.

## Errors

What the library refuses is thrown as a `QraceError`:

```js
import { QraceError, QuantumCircuit } from 'qrace';

try {
  QuantumCircuit.fromQasm('qubit q;\nh q');
} catch (error) {
  if (!(error instanceof QraceError)) {
    throw error;
  }
  console.log(`${error.line}:${error.column}: ${error.message}`);
}
```

`line` and `column` are where in a program the mistake is, from 1, and 0 if it is in none. `kind` is `'invalid
input'`, `'unsupported'` or `'internal error'`, a fault of qrace's own. A provider and what comes from it also
have `'connection error'`, `'timeout'` and `'backend error'`, for a [job that failed](provider.md#what-goes-wrong)
too.

An argument of another type is refused too, by its name, and nothing is made into a number: `{ shots: '10' }` is an
error, and not 10 shots. Options, noise and the values of parameters are plain objects, and a name they do not have is
refused.

## Memory

The library keeps circuits, states, observables and targets outside JavaScript's own memory. Each is freed some time
after nothing uses it, so a short program need not close any. Two are worth closing, with `close()` or with `using`,
which needs TypeScript or Node 24:

- **What a long loop makes.** Node frees what is no longer used only when the loop lets it do other work, at an
  `await` that waits. A loop that makes circuits without one keeps them all until it ends.
- **A state of many qubits.** One of 20 qubits takes 16 MiB, and one of 28 takes 4 GiB. The garbage collector is told of
  it, but runs when it chooses to.

```js
import { QuantumCircuit } from 'qrace';

let gateCount = 0;
for (let numQubits = 1; numQubits <= 1000; numQubits++) {
  const circuit = new QuantumCircuit(numQubits);
  circuit.h(0);
  gateCount += circuit.size();
  circuit.close();
}
console.log(gateCount);
```
