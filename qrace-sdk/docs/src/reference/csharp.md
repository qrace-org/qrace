# C\#

The package builds, draws and simulates circuits in .NET, and fits them to a device. Its names are Qiskit's in C#'s
casing: `measure_all` is `MeasureAll`.

> Every release has this package: [Installing](../../../../docs/src/installing.md) says how to get it.

```csharp
using Qrace;

using var circuit = new QuantumCircuit(2, 2);
circuit.H(0);
circuit.Cx(0, 1);
circuit.Measure([0, 1], [0, 1]);
Console.WriteLine(circuit.Draw());

var result = Simulator.Simulate(circuit, new SimulationOptions { Shots = 1000 });
foreach (var (bits, count) in result.GetCounts())
{
    Console.WriteLine($"{bits}: {count}");
}

Console.WriteLine(circuit.ToQasm());
```

It needs .NET 8 or later, on Linux with glibc 2.34 or later (x86_64 or arm64), as RHEL 9 has, or on macOS
(arm64).

A package can be made from the repository too, for the system it is made on, with Rust and the .NET 8
SDK:

```bash
bindings/csharp/scripts/build-library.sh
```

```bash
dotnet pack bindings/csharp/src
```

That puts a `.nupkg` file in `bindings/csharp/packages`. A project of yours takes it from there:

```bash
dotnet add package Qrace --source <path of the repository>/qrace-sdk/bindings/csharp/packages
```

The program above is `bindings/csharp/examples/Bell.cs`.

## Circuits

[Circuits](circuit.md) says what each method does. In C# they are:

| | |
|---|---|
| `new QuantumCircuit(numQubits, numClbits)` | Each is 0 if left out |
| `QuantumCircuit.FromQasm(text)`, `QuantumCircuit.FromQasmFile(path)` | The circuit a program is |
| `H`, `X`, `Y`, `Z`, `S`, `Sdg`, `T`, `Tdg`, `Sx`, `Id`, `P`, `Rx`, `Ry`, `Rz`, `U`, `Cx`, `Cy`, `Cz`, `Ch`, `Cp`, `Crx`, `Cry`, `Crz`, `Cu`, `Swap`, `Ccx`, `Cswap` | The gates, with [Qiskit's order of arguments](circuit.md#gates): `Rz(phi, qubit)` |
| `Append(name, angles, qubits)` | A gate by its name |
| `Measure(qubit, clbit)`, `Measure(qubits, clbits)` | A qubit into a bit, or a list of qubits into a list of bits |
| `MeasureAll()`, `Reset(qubit)` | |
| `Barrier(0, 1)`, `Barrier()` | On these qubits, or on all of them |
| `Delay(duration, qubits, unit)` | A qubit or a list of them, and `"ns"`, `"us"`, `"ms"` or `"s"` |
| `AddQuantumRegister(size, name)`, `AddClassicalRegister(size, name)` | |
| `NumQubits`, `NumClbits`, `Qregs`, `Cregs`, `Parameters` | Properties, as they are in Qiskit |
| `Rx("2 * theta", 0)`, `AppendExpressions(name, angles, qubits)` | A gate whose angles are the text of expressions with [parameters in it](circuit.md#parameters) |
| `AssignParameters(values)` | A new circuit, with the values of a dictionary |
| `Compose(other, qubits, clbits)`, `Inverse()`, `Control(numCtrlQubits)`, `Power(exponent)` | A new circuit, [made of others](circuit.md#circuits-of-circuits): `circuit.Compose(other, [2, 0])`. One control is added if no number is given |
| `Copy()`, `Depth()`, `Size()`, `ToQasm()` | |
| `CountOps()` | A dictionary of names and numbers |
| `Instructions()` | [What the circuit does](evaluation.md#instructions), each gate, measurement and wait: its `Name`, `Params`, `Qubits` and `Clbits`, and for an `if_else` a `Condition`, an `IfBlock` and an `ElseBlock` |
| `Draw()`, `Draw(new DrawOptions { Fold = 100 })` | The circuit as [text](drawing.md). A `Fold` of -1 is none |
| `DrawSvg()`, `DrawSvg(new SvgOptions { Fold = 20, Width = 600, Scale = 2, Theme = Theme.Dark })` | The circuit as SVG |
| `DrawLatex()`, `DrawLatex(new LatexOptions { Fold = 20 })` | The circuit as [LaTeX](drawing.md#as-latex), for a paper |

A list of qubits is any `IEnumerable<int>`: `[0, 1]`, an array or `Enumerable.Range(0, 5)`.

`Qasm.Format(text)` formats a program, and `Qasm.ConvertQasm2(text)` writes an OpenQASM 2 program as OpenQASM 3.

```csharp
using Qrace;

using var circuit = QuantumCircuit.FromQasm("input float theta; qubit q; rx(theta) q;");
var values = new Dictionary<string, double> { ["theta"] = Math.PI / 2 };
using var assigned = circuit.AssignParameters(values);
Console.WriteLine(assigned.Draw());
```

## Simulating

```csharp
using Qrace;

using var circuit = new QuantumCircuit(2);
circuit.H(0);
circuit.Cx(0, 1);
circuit.MeasureAll();

var options = new SimulationOptions
{
    Shots = 1000,
    Seed = 7,
    Noise = new NoiseModel
    {
        Depolarizing = 0.001,
        Relaxation = new Relaxation { T1 = 50e-6, T2 = 70e-6, GateSeconds = 20e-9 },
    },
};
var result = Simulator.Simulate(circuit, options);
Console.WriteLine(result.GetCounts()["00"]);
```

| Option | |
|---|---|
| `Shots` | How many times the circuit is run: 1024 if left out |
| `Seed` | What the random numbers start from. `result.Seed` is the one a run had |
| `MaxQubits` | The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out |
| `Noise` | A [noise model](simulator.md#noise): `BitFlip`, `PhaseFlip`, `Depolarizing`, `DepolarizingTwoQubit`, `DepolarizingPair`, `Readout0As1`, `Readout1As0`, `Relaxation`, `Local` |
| `Noise.Local` | The [noise of some gates or qubits](simulator.md#noise-of-some-gates-or-qubits): a list of `new LocalNoise { Gate = "cx", Qubits = [0, 1], Noise = noise }` |

Counts are an `IReadOnlyDictionary<string, long>`, in the order of their keys. `Counts.DrawHistogramSvg(counts,
options)` draws them as an [SVG chart](drawing.md#a-histogram-of-counts): those of a simulation, or any dictionary of the same type.
`Counts.DrawHistogramOfRunsSvg(runs, options)` compares up to 4 runs, each a `new NamedCounts("ideal", counts)`.
`HistogramOptions` has a `Scale`, a `Theme` and `ShouldShowProbabilities`.

### In a program that does other work

The methods of `Simulator`, and `Transpiler.Transpile`, may take long, and work until they are done. They have no
`Async` form, as .NET's own guidance is for a method that only computes. `Task.Run` puts one on another thread, so that
a window or a server goes on answering:

```csharp
using Qrace;

using var circuit = new QuantumCircuit(1);
circuit.H(0);
circuit.MeasureAll();

var result = await Task.Run(() => Simulator.Simulate(circuit));
Console.WriteLine(result.Shots);
```

A circuit is used by one call at a time, and a call on another thread waits for its turn. These methods work on a
copy, so nothing waits for them to end. A simulation cannot be stopped once it runs.

## States and observables

```csharp
using Qrace;

using var circuit = new QuantumCircuit(2);
circuit.H(0);
circuit.Cx(0, 1);

using var state = Simulator.GetStatevector(circuit);
using var observable = SparsePauliOp.FromList([("ZZ", 1), ("XX", 0.5)]);
foreach (var (bits, probability) in state.ProbabilitiesDict())
{
    Console.WriteLine($"{bits}: {probability:F3}");
}
Console.WriteLine(state.ExpectationValue(observable));
```

| | |
|---|---|
| `Simulator.GetStatevector(circuit)` | The [state](observables.md#from-a-state) a circuit that measures nothing leaves |
| `Statevector.FromLabel(label)` | A [state](observables.md#from-a-label) with a letter a qubit, such as `+0` |
| `state.Probabilities()` | An array of `double`, for a state of any size |
| `state.Amplitudes()`, `state.Amplitude(index)` | An array of `System.Numerics.Complex`, for 20 qubits at most, and one of them, for a state of any size |
| `state.ProbabilitiesDict()` | A dictionary of the values that can be measured, for 20 qubits at most |
| `Simulator.GetExpectationValue(circuit, observable)` | What an observable is expected to measure of a circuit, with no state asked for: also of a [Clifford circuit](observables.md#from-a-circuit) on up to 10,000 qubits |
| `Simulator.EstimateExpectationValue(circuit, observable, options)` | What it is expected to measure [on noisy qubits](observables.md#on-noisy-qubits), or after what the circuit measures: the mean over the shots |
| `state.ExpectationValue(observable)`, `Counts.GetExpectationValue(counts, observable)` | What an observable is expected to measure |

### Gradients

`Simulator.GetGradient` gives how fast the value of an observable grows with each parameter, for an optimizer that goes
downhill:

```csharp
using Qrace;

using var energy = SparsePauliOp.FromList([("ZZ", 1), ("XI", 0.5), ("IX", 0.5)]);
using var ansatz = Algorithms.RealAmplitudes(2, Entanglement.Linear, 1);

var names = ansatz.Parameters;
var angles = names.ToDictionary(name => name, _ => 0.1);
for (var step = 0; step < 200; step++)
{
    var gradient = Simulator.GetGradient(ansatz, angles, energy);
    for (var index = 0; index < names.Count; index++)
    {
        angles[names[index]] -= 0.2 * gradient[index];
    }
}
Console.WriteLine(string.Join(", ", angles));
```

It is a `double[]` with a number a parameter, in the order of `circuit.Parameters`. Every parameter is given a value.
[Gradients](observables.md#gradients) says which circuits have one.

## Ready-made circuits

[Ready-made circuits](algorithms.md) says what each is for. In C# they are the methods of `Algorithms`, and each gives
a `QuantumCircuit`:

```csharp
using Qrace;

using var oracle = Algorithms.GroverOracle(["10110"]);
using var step = Algorithms.GroverOperator(oracle);
var numSteps = Algorithms.OptimalNumIterations(1, 5); // 1 value marked, of the 32 of 5 qubits

using var start = new QuantumCircuit(5);
for (var qubit = 0; qubit < 5; qubit++)
{
    start.H(qubit);
}
using var steps = step.Power(numSteps);
using var search = start.Compose(steps);
using var state = Simulator.GetStatevector(search);
Console.WriteLine(state.ProbabilitiesDict()["10110"]);
```

| | |
|---|---|
| `Qft(numQubits)`, `PhaseEstimation(numEvaluationQubits, unitary)` | |
| `GroverOracle(markedStates)`, `GroverOperator(oracle, statePreparation)` | The values are texts, as keys of counts. The search starts from every value alike if `statePreparation` is left out |
| `OptimalNumIterations(numSolutions, numQubits)` | An `int` |
| `RealAmplitudes(numQubits, entanglement, reps)`, `EfficientSu2(numQubits, entanglement, reps)` | The entanglement is `Entanglement.ReverseLinear`, as if left out, `Linear`, `Circular` or `Full`. There are 3 `reps` if left out |
| `QaoaAnsatz(costOperator, reps)` | The cost is a `SparsePauliOp`. There is 1 of `reps` if left out |
| `Adder(numStateQubits)`, `Multiplier(numStateQubits)` | |
| `PrepareState(amplitudes)` | Any `IEnumerable<Complex>`, such as what `state.Amplitudes()` gives |

## Fitting a circuit to a device

```csharp
using Qrace;

using var circuit = new QuantumCircuit(3);
circuit.H(0);
circuit.Cx(0, 1);
circuit.Cx(0, 2);
circuit.MeasureAll();

using var target = new Target(3, [(0, 1), (1, 2)], ["rx", "ry", "rz", "cz"]);
var fitted = Transpiler.Transpile(circuit, target, new TranspileOptions { OptimizationLevel = 3 });
Console.WriteLine(fitted.Circuit.ToQasm());
Console.WriteLine(string.Join(", ", fitted.FinalLayout));
```

[Fitting a circuit to a device](transpiler.md) says what is done, and what is refused. In C# it is:

| | |
|---|---|
| `new Target(numQubits, couplingMap, basisGates)` | A device of qubits numbered from 0 |
| `Target.FromDeviceConfig(text)` | The one a device configuration of qrace-control describes, in JSON or YAML |
| `target.Qubits`, `target.CouplingMap` | The numbers of its qubits, and the pairs of them a gate can be on |
| `Transpiler.Transpile(circuit, target, options)` | The `Circuit`, on hardware qubits, its `InitialLayout` and its `FinalLayout` |

The options are `OptimizationLevel`, from 0 to 3 and 2 if left out, `InitialLayout`, a list of the target's qubits,
and `ShouldResetQubits`, which is `true` if left out.

qrace-control [runs the fitted circuit](../running-on-hardware.md) and gives, for each bit, a 0 or a 1 for every
measurement into it, shot by shot. `Counts.FromShots` counts them under the keys a simulation has:

```csharp
using Qrace;

using var circuit = QuantumCircuit.FromQasm("bit[2] c; c[0] = measure $0; c[1] = measure $1;");
var measured = new Dictionary<string, double[]>
{
    ["c[0]"] = [0, 1, 1],
    ["c[1]"] = [0, 0, 1],
};
foreach (var (bits, count) in Counts.FromShots(circuit, measured))
{
    Console.WriteLine($"{bits}: {count}");
}
```

The circuit is the one that ran, that of `Transpiler.Transpile`.

## Running on a backend

A [backend](provider.md) is a quantum computer that takes circuits as jobs, through a server at any address:

```csharp,ignore
using Qrace;

using var provider = new Provider("http://localhost:8012/api/v1", "my-token");
using var backend = provider.GetBackend("sim_2q");
using var target = backend.Target();
var fitted = Transpiler.Transpile(circuit, target);
using var job = backend.Run(fitted.Circuit, new RunOptions { Shots = 1000 });
foreach (var (bits, count) in job.Result().GetCounts())
{
    Console.WriteLine($"{bits}: {count}");
}
```

| | |
|---|---|
| `new Provider(url, token)` | The cloud, and a token from its page Tokens |
| `Provider.WithKey(url, client, keyFile)` | [A runner itself](provider.md#straight-to-a-runner), with a private key it knows the public one of |
| `provider.ForUser(user)` | The same runner for one of your own users |
| `provider.Backends()`, `provider.GetBackend(name)` | The backends it knows, or the one of a name |
| `provider.Job(jobId)` | A job that was sent before |
| `provider.Projects()`, `provider.Requests()` | Each `Project` [with the time left](provider.md#projects-and-their-time), and each `Request`, with the answer |
| `provider.CreateTimeRequest(projectId, qpuSeconds, reason)` | Asks for more time, and gives the request's id |
| `backend.Name`, `Version`, `Description`, `NumQubits`, `IsOnline`, `IsSimulator` | What the server said of it |
| `backend.Target()` | Its gates and couplings, asked of the server |
| `backend.Run(circuits, options)` | Sends one circuit or several, as one `Job`, [measured](provider.md#shots-points-and-signals) as the `MeasLevel` and `MeasReturn` of the `RunOptions` say. The `ProjectId` is [the project](provider.md#projects-and-their-time) whose time it takes |
| `backend.BookingRules()` | A `BookingRules`: [what a booking may be](provider.md#bookings) |
| `backend.Bookings()`, `backend.MyBookings()` | The bookings that have not ended, or your own, each a `Booking` |
| `backend.CreateBooking(startsAt, endsAt)`, `backend.ChangeBooking(bookingId, startsAt, endsAt)`, `backend.CancelBooking(bookingId)` | Books the backend and gives the booking's id, moves the booking, or cancels it. The times are `DateTimeOffset`s |
| `job.JobId`, `job.Status()` | Its id, and how far it is: a `JobStatus`, of which `status.IsFinal()` says whether the job has ended |
| `job.Wait(timeout, cancellationToken)` | The `JobStatus` once it has ended, or the `TimeSpan` is over |
| `job.Result(cancellationToken)` | Waits for its end, and gives a `JobResult` |
| `job.Data(cancellationToken)`, `job.SaveData(path, cancellationToken)` | Waits for its end, and gives [all that it measured](provider.md#the-data-of-a-job) as `JobData`, or saves it |
| `job.Cancel()` | Asks the backend to cancel it |
| `result.Shots`, `result.GetCounts(circuit)` | How many times each circuit was run, and what one of them measured |
| `result.GetMemory(circuit)` | The bits of each shot, in the order they were run |
| `result.GetPoints(circuit)` | At `MeasLevel.Kerneled` and `Raw`, the points of each measured bit, as `Complex` numbers |
| `JobData.Read(path)` | The data of a job that `SaveData` saved |
| `data.Measurements()` | Each `Measurement`: its `Circuit`, `Qubit`, `Clbit`, `Points()`, and the `Frequency` and `Start` of a signal |

A `CancellationToken` ends a wait within a second or so, and the job goes on. A server that is slow to answer is waited
for first.

## Errors

What the library refuses is thrown as a `QraceException`:

```csharp
using Qrace;

try
{
    using var circuit = QuantumCircuit.FromQasm("qubit q;\nh q");
}
catch (QraceException error)
{
    Console.WriteLine($"{error.Kind} at {error.Line}:{error.Column}: {error.Message}");
}
```

`Line` and `Column` are where in a program the mistake is, from 1, and 0 if it is in none. `Kind` is
`ErrorKind.InvalidInput`, `ErrorKind.Unsupported` or `ErrorKind.InternalError`, a fault of qrace's own. A provider
and what comes from it also have `ErrorKind.ConnectionError`, `ErrorKind.Timeout` and `ErrorKind.BackendError`, for a
[job that failed](provider.md#what-goes-wrong) too.

An argument that is a mistake in the program that calls is .NET's own exception, with the name of the argument: an
`ArgumentNullException` for a null, an `ArgumentOutOfRangeException` for a qubit or a number of shots below 0, and an
`ArgumentException` for a text with a zero character in it, or for a bit that `Counts.FromShots` is given a null for.
What is used after it is disposed of is an `ObjectDisposedException`.

## Memory

A `QuantumCircuit`, a `Statevector`, a `SparsePauliOp` and a `Target` hold memory of the library's, outside that of
.NET. `using`, or `Dispose()`, gives it back at once. One that is not disposed of is freed by the garbage collector
some time after nothing uses it, which may be late. Two are worth a `using`:

- **A circuit of many gates, or one that a loop makes.** The garbage collector does not know how much memory a circuit
  takes, and may not run at all: a loop that reads a program of 20,000 gates again and again takes gigabytes in seconds.
- **A state of many qubits.** One of 20 qubits takes 16 MiB, and one of 28 takes 4 GiB. The garbage collector is told of
  it, but runs when it chooses to.
