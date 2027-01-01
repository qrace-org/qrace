# Dart

The package builds, draws and simulates circuits in Dart, and fits them to a device. Its names are Qiskit's, in Dart's
own casing.

> Every release has this package: [Installing](../../../../docs/src/installing.md) says how to get it.

```dart
import 'package:qrace/qrace.dart';

Future<void> main() async {
  final circuit = QuantumCircuit(2, 2)
    ..h(0)
    ..cx(0, 1)
    ..measure([0, 1], [0, 1]);
  print(circuit.draw());

  final result = await simulate(circuit, shots: 1000);
  result.getCounts().forEach((bits, count) => print('$bits: $count'));

  print(circuit.toQasm());
}
```

It needs Dart 3.10 or later, on Linux with glibc 2.34 or later (x86_64 or arm64), as RHEL 9 has, or on macOS
(arm64). It has no library for Android, iOS or the web.

A package can be made from the repository too, for the system it is made on, with Rust:

```bash
tar -xzf "$(bindings/dart/scripts/build-package.sh)" -C ..
```

That unpacks the folder `qrace` beside the repository's own, and a program names it in its `pubspec.yaml`:

```yaml
dependencies:
  qrace:
    path: /path/to/qrace
```

`dart build cli` builds a program into a folder, with the library in it. Flutter puts it into an app for
Linux or macOS too. `dart compile exe` cannot, and refuses.

An app for macOS has to leave out Macs with Intel, for which there is no library: add `EXCLUDED_ARCHS = x86_64` to its
`macos/Runner/Configs/Release.xcconfig`.

The program above is `bindings/dart/example/bell.dart`.

## Circuits

[Circuits](circuit.md) says what each method does. In Dart they are:

| | |
|---|---|
| `QuantumCircuit(numQubits, numClbits)` | Each is 0 if left out |
| `QuantumCircuit.fromQasm(text)`, `QuantumCircuit.fromQasmFile(path)` | The circuit a program is |
| `h`, `x`, `y`, `z`, `s`, `sdg`, `t`, `tdg`, `sx`, `id`, `p`, `rx`, `ry`, `rz`, `u`, `cx`, `cy`, `cz`, `ch`, `cp`, `crx`, `cry`, `crz`, `cu`, `swap`, `ccx`, `cswap` | The gates, with [Qiskit's order of arguments](circuit.md#gates): `rz(phi, qubit)` |
| `append(name, angles, qubits)` | A gate by its name |
| `measure(qubits, clbits)` | A list of qubits into a list of bits: `measure([0], [0])` for one |
| `measureAll()`, `reset(qubit)` | |
| `barrier([0, 1])`, `barrier()` | On these qubits, or on all of them |
| `delay(duration, qubits, unit)` | A list of qubits, and `'ns'`, `'us'`, `'ms'` or `'s'` |
| `addQuantumRegister(size, name)`, `addClassicalRegister(size, name)` | |
| `numQubits`, `numClbits`, `parameters` | |
| `qregs`, `cregs` | A list of `Register`, each with a `name` and a `size` |
| `appendExpressions('rx', ['2 * theta'], [0])` | A gate whose angles are the text of expressions with [parameters in it](circuit.md#parameters) |
| `assignParameters({'theta': 0.5})` | A new circuit |
| `compose(other, qubits: [2, 0], clbits: [])`, `inverse()`, `control(numCtrlQubits)`, `power(exponent)` | A new circuit, [made of others](circuit.md#circuits-of-circuits). One control is added if no number is given |
| `copy()`, `depth()`, `size()`, `toQasm()` | |
| `countOps()` | A map of names and numbers |
| `instructions()` | [What the circuit does](evaluation.md#instructions), each gate, measurement and wait: its `name`, `params`, `qubits` and `clbits`, and for an `if_else` a `condition`, an `ifBlock` and an `elseBlock` |
| `draw(fold: 100)`, `drawSvg(fold: 25, width: 600, scale: 2, theme: Theme.dark)`, `drawLatex(fold: 25)` | The circuit as [text, SVG or LaTeX](drawing.md). A `fold` of -1 is none. `print(circuit)` draws it as text |

What adds to a circuit gives nothing back: a cascade, `..`, adds one thing after another.

`formatQasm(text)` formats a program, and `convertQasm2(text)` writes an OpenQASM 2 program as OpenQASM 3.

## Simulating

```dart
import 'package:qrace/qrace.dart';

Future<void> main() async {
  final circuit = QuantumCircuit(2)
    ..h(0)
    ..cx(0, 1)
    ..measureAll();

  const relaxation = Relaxation(t1: 50e-6, t2: 70e-6, gateSeconds: 20e-9);
  const noise = NoiseModel(depolarizing: 0.001, relaxation: relaxation);
  final result = await simulate(circuit, shots: 1000, seed: 7, noise: noise);
  print(result.getCounts()['00']);
}
```

| Option | |
|---|---|
| `shots` | How many times the circuit is run: 1024 if left out |
| `seed` | What the random numbers start from. `result.seed` is the one a run had. It may be below 0: Dart has no larger number for the upper half of the seeds |
| `maxQubits` | The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out |
| `noise` | A [noise model](simulator.md#noise): `bitFlip`, `phaseFlip`, `depolarizing`, `depolarizingTwoQubit`, `depolarizingPair`, `readout0As1`, `readout1As0`, `relaxation`, `local` |
| `noise.local` | The [noise of some gates or qubits](simulator.md#noise-of-some-gates-or-qubits): a list of `LocalNoise(noise, gate: 'cx', qubits: [0, 1])` |

Counts are a map, in the order of their keys. `drawHistogramSvg(counts, scale: 1, theme: Theme.light,
shouldShowProbabilities: false)` draws them as an [SVG chart](drawing.md#a-histogram-of-counts): those of a simulation, or any map of
the same shape. `drawHistogramOfRunsSvg({'ideal': ideal, 'noisy': noisy})` compares up to 4 runs, with the same options.

`simulate`, `getStatevector`, `getExpectationValue`, `estimateExpectationValue`, `getGradient` and `transpile` may take
long. Each gives a future and runs in an isolate of its own, so that other events go on meanwhile. It works on the
circuit as it was when it was called, which may be changed or closed before it is done. A call cannot be stopped once it
runs.

## States and observables

```dart
import 'package:qrace/qrace.dart';

Future<void> main() async {
  final circuit = QuantumCircuit(2)
    ..h(0)
    ..cx(0, 1);

  final state = await getStatevector(circuit);
  final observable = SparsePauliOp.fromList([('ZZ', 1), ('XX', 0.5)]);
  print(state.probabilitiesDict());
  print(state.expectationValue(observable));
}
```

| | |
|---|---|
| `getStatevector(circuit)` | The [state](observables.md#from-a-state) a circuit that measures nothing leaves |
| `Statevector.fromLabel(label)` | A [state](observables.md#from-a-label) with a letter a qubit, such as `+0` |
| `state.probabilities()` | A list of numbers, for a state of any size |
| `state.amplitudes()`, `state.amplitude(index)` | A list of `Complex`, for 20 qubits at most, and one of them, for a state of any size |
| `state.probabilitiesDict()` | A map of the values that can be measured, for 20 qubits at most |
| `getExpectationValue(circuit, observable)` | What an observable is expected to measure of a circuit, with no state asked for: also of a [Clifford circuit](observables.md#from-a-circuit) on up to 10,000 qubits |
| `estimateExpectationValue(circuit, observable, shots: …, noise: …)` | What it is expected to measure [on noisy qubits](observables.md#on-noisy-qubits), or after what the circuit measures: the mean over the shots |
| `state.expectationValue(observable)`, `getExpectationValueOfCounts(counts, observable)` | What an observable is expected to measure |

### Gradients

`getGradient` gives how fast the value of an observable grows with each parameter, for an optimizer that goes downhill:

```dart
import 'package:qrace/qrace.dart';

Future<void> main() async {
  final energy = SparsePauliOp.fromList([('ZZ', 1), ('XI', 0.5), ('IX', 0.5)]);
  final ansatz = realAmplitudes(2, entanglement: Entanglement.linear, reps: 1);

  final angles = {for (final name in ansatz.parameters) name: 0.1};
  for (var step = 0; step < 200; step++) {
    final gradient = await getGradient(ansatz, angles, energy);
    for (final (index, name) in ansatz.parameters.indexed) {
      angles[name] = angles[name]! - 0.2 * gradient[index];
    }
  }
  print(await getExpectationValue(ansatz.assignParameters(angles), energy));
}
```

It is a list with a number a parameter, in the order of `circuit.parameters`. Every parameter is given a value.
[Gradients](observables.md#gradients) says which circuits have one.

## Ready-made circuits

[Ready-made circuits](algorithms.md) says what each is for. In Dart each is a function that gives a `QuantumCircuit`:

```dart
import 'package:qrace/qrace.dart';

Future<void> main() async {
  final step = groverOperator(groverOracle(['10110']));
  final numSteps = optimalNumIterations(numSolutions: 1, numQubits: 5);

  final start = QuantumCircuit(5);
  for (var qubit = 0; qubit < 5; qubit++) {
    start.h(qubit);
  }
  final state = await getStatevector(start.compose(step.power(numSteps)));
  print(state.probabilitiesDict()['10110']);
}
```

| | |
|---|---|
| `qft(numQubits)`, `phaseEstimation(numEvaluationQubits, unitary)` | |
| `groverOracle(markedStates)`, `groverOperator(oracle, statePreparation: start)` | The values are texts, as keys of counts. The search starts from every value alike if `statePreparation` is left out |
| `optimalNumIterations(numSolutions: 1, numQubits: 5)` | A number |
| `realAmplitudes(numQubits, entanglement: Entanglement.full, reps: 2)`, `efficientSu2`, the same | The entanglement is `reverseLinear`, as if left out, `linear`, `circular` or `full`. There are 3 `reps` if left out |
| `qaoaAnsatz(costOperator, reps: 2)` | The cost is a `SparsePauliOp`. There is 1 of `reps` if left out |
| `adder(numStateQubits)`, `multiplier(numStateQubits)` | |
| `prepareState(amplitudes)` | A list of `Complex`, as `state.amplitudes()` gives |

They are made by the call itself, not in an isolate, though a large one takes seconds.

## Fitting a circuit to a device

```dart
import 'package:qrace/qrace.dart';

Future<void> main() async {
  final circuit = QuantumCircuit(3)
    ..h(0)
    ..cx(0, 1)
    ..cx(0, 2)
    ..measureAll();

  final target = Target(3, [(0, 1), (1, 2)], ['rx', 'ry', 'rz', 'cz']);
  final fitted = await transpile(circuit, target, optimizationLevel: 3);
  print(fitted.circuit.toQasm());
  print('${fitted.initialLayout} ${fitted.finalLayout}');
}
```

[Fitting a circuit to a device](transpiler.md) says what is done, and what is refused. In Dart it is:

| | |
|---|---|
| `Target(numQubits, couplingMap, basisGates)` | A device of qubits numbered from 0 |
| `Target.fromDeviceConfig(text)` | The one a device configuration of qrace-control describes, in JSON or YAML |
| `target.qubits`, `target.couplingMap` | The numbers of its qubits, and the pairs of them a gate can be on |
| `transpile(circuit, target)` | A future of the `circuit`, on hardware qubits, its `initialLayout` and its `finalLayout` |

The options of `transpile` are `optimizationLevel`, from 0 to 3 and 2 if left out, `initialLayout`, a list of the
target's qubits, and `shouldResetQubits`, which is `true` if left out.

qrace-control [runs the fitted circuit](../running-on-hardware.md) and gives, for each bit, a 0 or a 1 for every
measurement into it, shot by shot. `getCountsOfShots` counts them under the keys a simulation has:

```dart
import 'package:qrace/qrace.dart';

void main() {
  final circuit = QuantumCircuit.fromQasm(r'bit[2] c; c[0] = measure $0; c[1] = measure $1;');
  final counts = getCountsOfShots(circuit, {
    'c[0]': [0, 1, 1],
    'c[1]': [0, 0, 1],
  });
  print(counts);
}
```

The circuit is the one that ran, that of `transpile`.

## Running on a backend

A [backend](provider.md) is a quantum computer that takes circuits as jobs, through a server at any address:

```dart,ignore
import 'package:qrace/qrace.dart';

Future<void> main() async {
  final backend = await Provider('http://localhost:8012/api/v1', token: 'my-token').getBackend('sim_2q');
  final fitted = await transpile(circuit, await backend.target());
  final job = await backend.run(fitted.circuit, shots: 1000);
  print((await job.result()).getCounts());
}
```

| | |
|---|---|
| `Provider(url, token: token)` | The cloud, and a token from its page Tokens |
| `Provider.withKey(url, client: client, keyFile: keyFile)` | [A runner itself](provider.md#straight-to-a-runner), with a private key it knows the public one of |
| `provider.forUser(user)` | The same runner for one of your own users |
| `provider.backends()`, `provider.getBackend(name)` | The backends it knows, or the one of a name |
| `provider.job(jobId)` | A job that was sent before |
| `provider.projects()`, `provider.requests()` | Each `Project` [with the time left](provider.md#projects-and-their-time), and each `Request`, with the answer |
| `provider.createTimeRequest(projectId, qpuSeconds, reason)` | Asks for more time, and gives the request's id |
| `backend.name`, `version`, `description`, `numQubits`, `isOnline`, `isSimulator` | What the server said of it |
| `backend.target()` | Its gates and couplings, asked of the server |
| `backend.run(circuit, shots: 1024)`, `backend.runAll(circuits, shots: 1024)` | Sends one circuit or several, as one `Job`, [measured](provider.md#shots-points-and-signals) as `measLevel: MeasLevel.kerneled` and `measReturn: MeasReturnType.average` say. `projectId` is [the project](provider.md#projects-and-their-time) whose time it takes |
| `backend.bookingRules()` | A `BookingRules`: [what a booking may be](provider.md#bookings) |
| `backend.bookings()`, `backend.myBookings()` | The bookings that have not ended, or your own, each a `Booking` |
| `backend.createBooking(startsAt, endsAt)`, `backend.changeBooking(bookingId, startsAt, endsAt)`, `backend.cancelBooking(bookingId)` | Books the backend and gives the booking's id, moves the booking, or cancels it. The times are `DateTime`s |
| `job.jobId`, `job.status()` | Its id, and how far it is: a `JobStatus`, of which `status.isFinal` says whether the job has ended |
| `job.wait(timeout: timeout)` | The `JobStatus` once it has ended, or the `Duration` is over |
| `job.result()` | Waits for its end, and gives a `JobResult` |
| `job.data()`, `job.saveData(path)` | Waits for its end, and gives [all that it measured](provider.md#the-data-of-a-job) as `JobData`, or saves it |
| `job.cancel()` | Asks the backend to cancel it |
| `result.shots`, `result.getCounts(circuit)` | How many times each circuit was run, and what one of them measured |
| `result.getMemory(circuit)` | The bits of each shot, in the order they were run |
| `result.getPoints(circuit)` | At `MeasLevel.kerneled` and `raw`, the points of each measured bit, as `Complex` numbers |
| `JobData.read(path)` | The data of a job that `saveData` saved |
| `data.measurements` | Each `Measurement`: its `circuit`, `qubit`, `clbit`, `points()`, and the `frequency` and `start` of a signal |

A `timeout` ends a wait, and the job goes on.

## Errors

What the library refuses is thrown as a `QraceException`:

```dart
import 'package:qrace/qrace.dart';

void main() {
  try {
    QuantumCircuit.fromQasm('qubit q;\nh q');
  } on QraceException catch (error) {
    print('${error.line}:${error.column}: ${error.message}');
  }
}
```

`line` and `column` are where in a program the mistake is, from 1, and 0 if it is in none. `kind` is
`ErrorKind.invalidInput`, `unsupported` or `internal`, a fault of qrace's own. A provider and what comes from it
also have `connectionError`, `timeout` and `backendError`, for a [job that failed](provider.md#what-goes-wrong) too.

A number the library has no room for, such as a qubit below 0, is a `RangeError`, and the use of a circuit that is
closed a `StateError`. Those are mistakes of a program, which Dart's guidelines say not to catch.

## Memory

The library keeps circuits, states, observables and targets outside Dart's own memory. Each is freed some time after
nothing uses it, so a short program need not close any. Dart does not see how much memory they hold, though, and may
be in no hurry: a state of 20 qubits takes 16 MiB, and one of 28 takes 4 GiB. `close()` frees one at once, which is
worth it where a loop makes large ones:

```dart
import 'package:qrace/qrace.dart';

Future<void> main() async {
  for (var numQubits = 1; numQubits <= 20; numQubits++) {
    final state = await getStatevector(QuantumCircuit(numQubits)..h(0));
    print(state.amplitude(0).real);
    await state.close();
  }
}
```

None of them can be sent to another isolate: send the text of a circuit, `toQasm()`, instead.
