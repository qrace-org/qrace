# Java

The package builds, draws and simulates circuits on the JVM, and fits them to a device. Its names are Qiskit's in Java's
casing: `measure_all` is `measureAll`.

> Every release has this package: [Installing](../../../../docs/src/installing.md) says how to get it.

```java
import qrace.QuantumCircuit;
import qrace.SimulationOptions;
import qrace.Simulator;
import java.util.List;

public class Bell {
    public static void main(String[] args) {
        try (QuantumCircuit circuit = new QuantumCircuit(2, 2)) {
            circuit.h(0);
            circuit.cx(0, 1);
            circuit.measure(List.of(0, 1), List.of(0, 1));
            System.out.println(circuit.draw());

            var result = Simulator.simulate(circuit, new SimulationOptions().withShots(1000));
            result.getCounts().forEach((bits, count) -> System.out.println(bits + ": " + count));

            System.out.println(circuit.toQasm());
        }
    }
}
```

It needs Java 22 or later, on Linux with glibc 2.34 or later (x86_64 or arm64), as RHEL 9 has, or on macOS
(arm64).

A package can be made from the repository too, for the system it is made on, with Rust and a JDK:

```bash
bindings/java/scripts/build-library.sh
```

```bash
bindings/java/gradlew --project-dir bindings/java publish
```

That makes `bindings/java/packages`, a Maven repository. A project of yours takes the package from there, with Gradle:

```kotlin
repositories {
    maven { url = uri("<path of the repository>/qrace-sdk/bindings/java/packages") }
}

dependencies {
    implementation("io.github.qrace-org:qrace:2027.1.4")
}
```

Java asks that a program allows its packages to call a library of C, and warns of it from version 24 on, unless it is
run with `--enable-native-access=ALL-UNNAMED`. A program that is a module writes `requires qrace;` and is run with
`--enable-native-access=qrace`. Where a drawing is printed as `???`, as in a container with no locale,
`-Dstdout.encoding=UTF-8` gives its lines.

The program above is `bindings/java/examples/Bell.java`. The other examples of this page are the body of a `main`, and
start with these lines:

```text
import qrace.*;
import java.util.*;
import java.util.concurrent.*;
```

## Circuits

[Circuits](circuit.md) says what each method does. In Java they are:

| | |
|---|---|
| `new QuantumCircuit(numQubits, numClbits)` | Each is 0 if left out |
| `QuantumCircuit.fromQasm(text)`, `QuantumCircuit.fromQasmFile(path)` | The circuit a program is. A path is a `Path` |
| `h`, `x`, `y`, `z`, `s`, `sdg`, `t`, `tdg`, `sx`, `id`, `p`, `rx`, `ry`, `rz`, `u`, `cx`, `cy`, `cz`, `ch`, `cp`, `crx`, `cry`, `crz`, `cu`, `swap`, `ccx`, `cswap` | The gates, with [Qiskit's order of arguments](circuit.md#gates): `rz(phi, qubit)` |
| `append(name, angles, qubits)` | A gate by its name: `append("rzz", List.of(0.5), List.of(0, 1))` |
| `measure(qubit, clbit)`, `measure(qubits, clbits)` | A qubit into a bit, or a list of qubits into a list of bits |
| `measureAll()`, `reset(qubit)` | |
| `barrier(0, 1)`, `barrier()` | On these qubits, or on all of them |
| `delay(duration, qubits, unit)` | A qubit or a list of them, and `"ns"`, `"us"`, `"ms"` or `"s"` |
| `addQuantumRegister(size, name)`, `addClassicalRegister(size, name)` | |
| `numQubits()`, `numClbits()`, `qregs()`, `cregs()`, `parameters()` | Qiskit's properties |
| `rx("2 * theta", 0)`, `appendExpressions(name, angles, qubits)` | A gate whose angles are the text of expressions with [parameters in it](circuit.md#parameters) |
| `assignParameters(values)` | A new circuit, with the values of a map |
| `compose(other, qubits, clbits)`, `inverse()`, `control(numCtrlQubits)`, `power(exponent)` | A new circuit, [made of others](circuit.md#circuits-of-circuits): `circuit.compose(other, List.of(2, 0))`. One control is added if no number is given |
| `copy()`, `depth()`, `size()`, `toQasm()` | |
| `countOps()` | A map of names and numbers |
| `instructions()` | [What the circuit does](evaluation.md#instructions), each gate, measurement and wait: its `name`, `params`, `qubits` and `clbits`, and for an `if_else` a `condition`, an `ifBlock` and an `elseBlock` |
| `draw()`, `draw(new DrawOptions().withFold(100))` | The circuit as [text](drawing.md). A fold of -1 is none |
| `drawSvg()`, `drawSvg(new SvgOptions().withFold(20).withWidth(600).withScale(2).withTheme(Theme.DARK))` | The circuit as SVG |
| `drawLatex()`, `drawLatex(new LatexOptions().withFold(20))` | The circuit as [LaTeX](drawing.md#as-latex), for a paper |

`Qasm.format(text)` formats a program, and `Qasm.convertQasm2(text)` writes an OpenQASM 2 program as OpenQASM 3.

```java
try (QuantumCircuit circuit = QuantumCircuit.fromQasm("input float theta; qubit q; rx(theta) q;");
    QuantumCircuit assigned = circuit.assignParameters(Map.of("theta", Math.PI / 2))) {
    System.out.println(assigned.draw());
}
```

## Simulating

```java
try (QuantumCircuit circuit = new QuantumCircuit(2)) {
    circuit.h(0);
    circuit.cx(0, 1);
    circuit.measureAll();

    NoiseModel noise = new NoiseModel()
        .withDepolarizing(0.001)
        .withRelaxation(new Relaxation(50e-6, 70e-6, 20e-9));
    SimulationOptions options = new SimulationOptions().withShots(1000).withSeed(7).withNoise(noise);
    SimulationResult result = Simulator.simulate(circuit, options);
    System.out.println(result.getCounts().get("00"));
}
```

| Option | |
|---|---|
| `withShots` | How many times the circuit is run: 1024 if left out |
| `withSeed` | What the random numbers start from. `result.seed()` is the one a run had. It may be below 0, as a `long` has a sign: `Long.toUnsignedString(result.seed())` is the number that other languages show |
| `withMaxQubits` | The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out |
| `withNoise` | A [noise model](simulator.md#noise), with `withBitFlip`, `withPhaseFlip`, `withDepolarizing`, `withDepolarizingTwoQubit`, `withDepolarizingPair`, `withReadout0As1`, `withReadout1As0`, `withRelaxation` and `withLocal` |
| `withLocal` of a noise model | The [noise of some gates or qubits](simulator.md#noise-of-some-gates-or-qubits): a list of `new LocalNoise("cx", List.of(0, 1), noise)` |

Options are records, which cannot be changed: each of these methods gives new options.

Counts are a `SortedMap<String, Long>`, in the order of their keys. A value that was never measured is not in it.
`Counts.drawHistogramSvg(counts, options)` draws them as an [SVG chart](drawing.md#a-histogram-of-counts): those of a simulation, or
any map of the same type. `Counts.drawHistogramOfRunsSvg(runs, options)` compares up to 4 runs, each a
`new NamedCounts("ideal", counts)`. `HistogramOptions` has `withScale`, `withTheme` and `withShouldShowProbabilities`.

### In a program that does other work

The methods of `Simulator`, and `Transpiler.transpile`, may take long, and work until they are done. `CompletableFuture`
puts one on another thread, so that a window or a server goes on answering:

```java
try (QuantumCircuit circuit = new QuantumCircuit(1)) {
    circuit.h(0);
    circuit.measureAll();

    CompletableFuture<SimulationResult> simulation =
        CompletableFuture.supplyAsync(() -> Simulator.simulate(circuit));
    System.out.println(simulation.join().shots());
}
```

A circuit is used by one call at a time, and a call on another thread waits for its turn. These methods work on a
copy, so nothing waits for them to end. A simulation cannot be stopped once it runs.

## States and observables

```java
List<PauliTerm> terms = List.of(new PauliTerm("ZZ", 1), new PauliTerm("XX", 0.5));
try (QuantumCircuit circuit = new QuantumCircuit(2); SparsePauliOp observable = SparsePauliOp.fromList(terms)) {
    circuit.h(0);
    circuit.cx(0, 1);
    try (Statevector state = Simulator.getStatevector(circuit)) {
        state.probabilitiesDict().forEach((bits, probability) -> System.out.println(bits + ": " + probability));
        System.out.println(state.expectationValue(observable));
    }
}
```

| | |
|---|---|
| `Simulator.getStatevector(circuit)` | The [state](observables.md#from-a-state) a circuit that measures nothing leaves |
| `Statevector.fromLabel(label)` | A [state](observables.md#from-a-label) with a letter a qubit, such as `+0` |
| `state.probabilities()` | An array of `double`, for a state of any size |
| `state.amplitudes()`, `state.amplitude(index)` | A list of `Complex`, for 20 qubits at most, and one of them, for a state of any size |
| `state.probabilitiesDict()` | A map of the values that can be measured, for 20 qubits at most |
| `Simulator.getExpectationValue(circuit, observable)` | What an observable is expected to measure of a circuit, with no state asked for: also of a [Clifford circuit](observables.md#from-a-circuit) on up to 10,000 qubits |
| `Simulator.estimateExpectationValue(circuit, observable, options)` | What it is expected to measure [on noisy qubits](observables.md#on-noisy-qubits), or after what the circuit measures: the mean over the shots |
| `state.expectationValue(observable)`, `Counts.getExpectationValue(counts, observable)` | What an observable is expected to measure |

### Gradients

`Simulator.getGradient` gives how fast the value of an observable grows with each parameter, for an optimizer that goes
downhill:

```java
List<PauliTerm> terms = List.of(new PauliTerm("ZZ", 1), new PauliTerm("XI", 0.5), new PauliTerm("IX", 0.5));
try (SparsePauliOp energy = SparsePauliOp.fromList(terms);
    QuantumCircuit ansatz = Algorithms.realAmplitudes(2, Entanglement.LINEAR, 1)) {
    List<String> names = ansatz.parameters();
    Map<String, Double> angles = new TreeMap<>();
    names.forEach(name -> angles.put(name, 0.1));
    for (int step = 0; step < 200; step++) {
        double[] gradient = Simulator.getGradient(ansatz, angles, energy);
        for (int index = 0; index < gradient.length; index++) {
            angles.put(names.get(index), angles.get(names.get(index)) - 0.2 * gradient[index]);
        }
    }
    System.out.println(angles);
}
```

It has a number a parameter, in the order of `circuit.parameters()`. Every parameter is given a value.
[Gradients](observables.md#gradients) says which circuits have one.

## Ready-made circuits

[Ready-made circuits](algorithms.md) says what each is for. In Java they are the methods of `Algorithms`, and each gives
a `QuantumCircuit`:

```java
int numSteps = Algorithms.optimalNumIterations(1, 5); // 1 value marked, of the 32 of 5 qubits
try (QuantumCircuit start = new QuantumCircuit(5);
    QuantumCircuit oracle = Algorithms.groverOracle(List.of("10110"));
    QuantumCircuit step = Algorithms.groverOperator(oracle);
    QuantumCircuit steps = step.power(numSteps)) {
    for (int qubit = 0; qubit < 5; qubit++) {
        start.h(qubit);
    }
    try (QuantumCircuit search = start.compose(steps); Statevector state = Simulator.getStatevector(search)) {
        System.out.println(state.probabilitiesDict().get("10110"));
    }
}
```

| | |
|---|---|
| `qft(numQubits)`, `phaseEstimation(numEvaluationQubits, unitary)` | |
| `groverOracle(markedStates)`, `groverOperator(oracle, statePreparation)` | The values are texts, as keys of counts. The search starts from every value alike if `statePreparation` is left out |
| `optimalNumIterations(numSolutions, numQubits)` | An `int` |
| `realAmplitudes(numQubits, entanglement, reps)`, `efficientSu2(numQubits, entanglement, reps)` | The entanglement is `Entanglement.REVERSE_LINEAR`, `LINEAR`, `CIRCULAR` or `FULL`. If it and `reps` are left out, they are `REVERSE_LINEAR` and 3 |
| `qaoaAnsatz(costOperator, reps)` | The cost is a `SparsePauliOp`. There is 1 of `reps` if left out |
| `adder(numStateQubits)`, `multiplier(numStateQubits)` | |
| `prepareState(amplitudes)` | A list of `Complex`, such as what `state.amplitudes()` gives |

## Fitting a circuit to a device

```java
List<Coupling> couplingMap = List.of(new Coupling(0, 1), new Coupling(1, 2));
try (QuantumCircuit circuit = new QuantumCircuit(3);
    Target target = new Target(3, couplingMap, List.of("rx", "ry", "rz", "cz"))) {
    circuit.h(0);
    circuit.cx(0, 1);
    circuit.cx(0, 2);
    circuit.measureAll();

    TranspileOptions options = new TranspileOptions().withOptimizationLevel(3);
    try (FittedCircuit fitted = Transpiler.transpile(circuit, target, options)) {
        System.out.println(fitted.circuit().toQasm());
        System.out.println(fitted.finalLayout());
    }
}
```

[Fitting a circuit to a device](transpiler.md) says what is done, and what is refused. In Java it is:

| | |
|---|---|
| `new Target(numQubits, couplingMap, basisGates)` | A device of qubits numbered from 0 |
| `Target.fromDeviceConfig(text)` | The one a device configuration of qrace-control describes, in JSON or YAML |
| `target.qubits()`, `target.couplingMap()` | The numbers of its qubits, and the pairs of them a gate can be on |
| `Transpiler.transpile(circuit, target, options)` | The `circuit()`, on hardware qubits, its `initialLayout()` and its `finalLayout()` |

The options are `withOptimizationLevel`, from 0 to 3 and 2 if left out, `withInitialLayout`, a list of the target's
qubits, and `withShouldResetQubits`, which is `true` if left out.

qrace-control [runs the fitted circuit](../running-on-hardware.md) and gives, for each bit, a 0 or a 1 for every
measurement into it, shot by shot. `Counts.fromShots` counts them under the keys a simulation has:

```java
try (QuantumCircuit circuit = QuantumCircuit.fromQasm("bit[2] c; c[0] = measure $0; c[1] = measure $1;")) {
    Map<String, double[]> measured = Map.of(
        "c[0]", new double[] {0, 1, 1},
        "c[1]", new double[] {0, 0, 1});
    Counts.fromShots(circuit, measured).forEach((bits, count) -> System.out.println(bits + ": " + count));
}
```

The circuit is the one that ran, that of `Transpiler.transpile`.

## Running on a backend

A [backend](provider.md) is a quantum computer that takes circuits as jobs, through a server at any address:

```java,ignore
try (Provider provider = new Provider("http://localhost:8012/api/v1", "my-token");
        Backend backend = provider.getBackend("sim_2q");
        Target target = backend.target();
        FittedCircuit fitted = Transpiler.transpile(circuit, target);
        Job job = backend.run(fitted.circuit(), new RunOptions().withShots(1000))) {
    System.out.println(job.result().getCounts());
}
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
| `backend.name()`, `version()`, `description()`, `numQubits()`, `isOnline()`, `isSimulator()` | What the server said of it |
| `backend.target()` | Its gates and couplings, asked of the server |
| `backend.run(circuits, options)` | Sends one circuit or several, as one `Job`, [measured](provider.md#shots-points-and-signals) as `withMeasLevel` and `withMeasReturn` of `RunOptions` say, by a `MeasLevel` and a `MeasReturnType`. `withProjectId` names [the project](provider.md#projects-and-their-time) whose time it takes |
| `backend.bookingRules()` | A `BookingRules`: [what a booking may be](provider.md#bookings) |
| `backend.bookings()`, `backend.myBookings()` | The bookings that have not ended, or your own, each a `Booking` |
| `backend.createBooking(startsAt, endsAt)`, `backend.changeBooking(bookingId, startsAt, endsAt)`, `backend.cancelBooking(bookingId)` | Books the backend and gives the booking's id, moves the booking, or cancels it. The times are `Instant`s |
| `job.jobId()`, `job.status()` | Its id, and how far it is: a `JobStatus`, of which `status.isFinal()` says whether the job has ended |
| `job.waitFor()`, `job.waitFor(timeout)` | The `JobStatus` once it has ended, or the `Duration` is over |
| `job.result()` | Waits for its end, and gives a `JobResult` |
| `job.data()`, `job.saveData(path)` | Waits for its end, and gives [all that it measured](provider.md#the-data-of-a-job) as `JobData`, or saves it |
| `job.cancel()` | Asks the backend to cancel it |
| `result.shots()`, `result.getCounts(circuit)` | How many times each circuit was run, and what one of them measured |
| `result.getMemory(circuit)` | The bits of each shot, in the order they were run |
| `result.getPoints(circuit)` | At `MeasLevel.KERNELED` and `RAW`, the points of each measured bit, as `Complex` numbers |
| `JobData.read(path)` | The data of a job that `saveData` saved |
| `data.measurements()` | Each `Measurement`: its `circuit()`, `qubit()`, `clbit()`, `points()`, and the `frequency()` and `start()` of a signal |

An interrupt ends a wait with an `InterruptedException` within a second or so, and the job goes on. A server that is
slow to answer is waited for first.

## Errors

What the library refuses is thrown as a `QraceException`, which is unchecked:

```java
try (QuantumCircuit circuit = QuantumCircuit.fromQasm("qubit q;\nh q")) {
    System.out.println(circuit.draw());
} catch (QraceException error) {
    System.out.println(error.getKind() + " at " + error.getLine() + ":" + error.getColumn());
    System.out.println(error.getMessage());
}
```

The line and the column are where in a program the mistake is, from 1, and 0 if it is in none. The kind is
`ErrorKind.INVALID_INPUT`, `ErrorKind.UNSUPPORTED` or `ErrorKind.INTERNAL_ERROR`, a fault of qrace's own. A
provider and what comes from it also have `ErrorKind.CONNECTION_ERROR`, `ErrorKind.TIMEOUT` and
`ErrorKind.BACKEND_ERROR`, for a [job that failed](provider.md#what-goes-wrong) too.

An argument that is a mistake in the program that calls is Java's own exception, with the name of the argument: a
`NullPointerException` for a null, in a list or a map too, and an `IllegalArgumentException` for a qubit or a number of
shots below 0, or for a text with a zero character in it. What is used after it is closed is an `IllegalStateException`.

## Memory

A `QuantumCircuit`, a `Statevector`, a `SparsePauliOp`, a `Target` and a `FittedCircuit` hold memory of the library's,
outside the heap of Java. `try`, or `close()`, gives it back at once. One that is not closed is freed some time after
nothing uses it, when Java collects its garbage, which may be late: Java does not know how much memory any of them
takes. Two are to be used in a `try`:

- **A state.** One of 20 qubits takes 16 MiB, and one of 28 takes 4 GiB.
- **A circuit of many gates, or one that a loop makes.** A loop that reads a program of 20,000 gates again and again
  can hold more than a gigabyte before Java collects any of it.
