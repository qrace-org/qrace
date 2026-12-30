# Design

qrace builds quantum circuits, draws them and simulates them. What it builds is an
[OpenQASM 3](https://openqasm.com) program, so a circuit goes to any tool that reads one. It is a Rust library
that exposes a C ABI, so any language that can call C can use it, and no Python runs at any point.

It is for the programmer who does not work in Python. Qiskit has a C API, but one that builds and transpiles
circuits only: it reads and writes no OpenQASM 3, draws nothing and simulates nothing.

To run on hardware, a circuit is sent as a job to a server, whose backend runs it, as the tergite SDK does for Python.
What is sent is the OpenQASM 3 the circuit is, and [qrace-control](https://github.com/qrace-org/qrace/tree/main/qrace-control) turns
it into what a controller plays. qrace knows no instrument.

![The parts of qrace-sdk](drawings/sdk.svg)

What is left to build is in [the roadmap](../../../ROADMAP.md).

## Scope

The first version covers:

- **Building a circuit**: registers, the gates of OpenQASM's `stdgates.inc`, `measure`, `reset`, `barrier` and
  `delay`, parameters, and circuits made from circuits.
- **Reading and writing OpenQASM 3**, with nothing lost on the way: `cal` and `defcal` blocks in OpenPulse are
  kept as they are.
- **Simulating**: every shot of a program, with what it measures mid-circuit and branches on, exactly or with
  noise.
- **Drawing**: a circuit, and what a run counted, as text for a terminal and as SVG for a page. A circuit also
  as LaTeX for a paper.
- **Fitting a circuit to a device**: its gates, and which qubits are coupled.
- **Sending circuits to a backend** as jobs, through a [Tergite](https://github.com/tergite) server, and reading
  what they measured.

It leaves out:

- **Driving instruments.** qrace-control does that, on a backend or in the program itself, and qrace gives it the
  circuit.
- **Pulses.** A calibration is carried through and never simulated: the twin of qrace-control simulates pulses on a
  chip.
- **Accounts and queues.** The server has those: qrace sends the token it is given.

## How a circuit travels

```
 your language ──► qrace: build, draw, simulate, fit to a device
                       │  a job: OpenQASM 3 text
                       ▼
                   a cloud and its runner, qrace-runner, which has
                   qrace-control: compile, run on a cluster or its twin ──► bits ──► qrace: counts, drawings
```

A program on the computer that has the instruments can also [give qrace-control the circuit](./running-on-hardware.md)
itself, with no server between.

Inside qrace:

```
QuantumCircuit ◄──── OpenQASM 3 text       read and written without loss
  │
  ├─ evaluate ──► instructions             gates, measurements, resets and delays on numbered qubits: what is
  │                                        drawn and fitted, and an `if` on what is measured with both its sides
  └─ simulate ──► counts                   the program run shot by shot, with what it measures and branches on
                                           (uses: shots, a seed, a noise model)
```

Each arrow is a function that can be called on its own. A circuit with parameters is given their values first.

## A circuit is an OpenQASM 3 program

A `QuantumCircuit` holds the syntax tree of a program, the one qrace-control's parser gives. A method that adds a
gate adds a statement to the tree. Reading a program is parsing it, and writing one is printing the tree.

- **Nothing is lost.** A program that was read is written back with every statement it had: loops, subroutines,
  calibrations and what qrace does not simulate among them.
- **There is one model.** What is drawn and simulated is what is written, so the three cannot disagree.
- **It costs a step.** Before a circuit is simulated or drawn its program is evaluated: loops are run, gate
  definitions and subroutines are opened, and constants are worked out.

## Names

Classes, methods and gates carry Qiskit's names and the order of its arguments, in the casing of each language:
`QuantumCircuit`, `QuantumRegister`, `ClassicalRegister`, `Parameter`, `h`, `cx`, `rz(theta, qubit)`, `measure`,
`measure_all`, `barrier`, `compose`, `inverse`, `control`, `power`, `assign_parameters`, `depth`, `count_ops`,
`draw`, `transpile`, `get_counts`, `Statevector`, `SparsePauliOp`.

Bits are ordered as in Qiskit and in OpenQASM: qubit 0 is the lowest bit of a state's number, and bit 0 is the
rightmost character of a count's key. A circuit that flips qubit 0 of two and measures both counts `01`.

A drawing looks as Qiskit's does: a wire a qubit, a double wire for the bits, and the same boxes.

Where qrace departs:

- **A circuit is a program.** It can hold what Qiskit's cannot write to OpenQASM 3, and holds nothing else.
- **A gate is named as `stdgates.inc` names it** where Qiskit's name differs.
- **There are no primitives.** A circuit is simulated by one function, and a backend runs circuits and counts what
  they measure. `Provider`, `Backend` and `Job` are named as Qiskit's, and a provider is given the URL of any server.
- **A result has its points apart from its bits**, `get_points` beside `get_memory`, where Qiskit's `get_memory` gives
  either. They are listed by the measured bit and then by the shot, so that those of one qubit are together.
- **`u` is OpenQASM's `U`**, which has a phase of half its first angle more than Qiskit's. No measurement
  shows it; a controlled `U` does, and `cu` is Qiskit's.
- **A qubit is a number.** A circuit read from a program numbers its qubits in the order they are declared,
  its hardware qubits first. Registers are added by `add_quantum_register` and `add_classical_register` in
  Rust, which has one function a name.
- **A kind of drawing is a function**: `draw` for text, `draw_svg` for SVG, `draw_latex` for LaTeX and
  `draw_histogram_svg` for counts, where Qiskit's `draw` takes an `output` and its histogram is `plot_histogram`. In
  JavaScript `draw` takes an `output` too: `'text'`, `'svg'` or `'latex'`. In C# they are the methods `Draw`,
  `DrawSvg` and `DrawLatex` of a circuit, and in Java `draw`, `drawSvg` and `drawLatex`. In C++ they
  are methods named as in Rust, in Swift `draw`, `drawSVG` and `drawLaTeX`, in Dart as in Java, and in Go `Draw`,
  `DrawSVG` and `DrawLaTeX`.
- **LaTeX is drawn by the package quantikz**, where Qiskit writes qcircuit: its source is short enough to edit by hand
  in a paper.
- **A ready-made circuit is a function**, `prepare_state`, `adder` and `multiplier` among them, where Qiskit has classes
  and methods. How an ansatz ties its qubits is an `Entanglement`, not a text, except in JavaScript and Python, where
  it is Qiskit's: `'reverse_linear'`.
- **The parameters of an ansatz are `theta_0`, `beta_0` and `gamma_0`**, as an input of a program is named, where
  Qiskit's are `θ[0]`.
- **What may take long gives a promise in JavaScript**: `simulate`, `getStatevector`, `getExpectationValue`,
  `estimateExpectationValue`, `getGradient` and `transpile`. Each works on the circuit as it was when it was called. The
  ready-made circuits are the exception: the call itself makes them, though a large one takes seconds.
- **C# and Java have no function outside a class**, so each is in one named for its topic. In C# they are
  `Simulator.Simulate`, `Simulator.GetStatevector`, `Simulator.GetExpectationValue`,
  `Simulator.EstimateExpectationValue`, `Simulator.GetGradient`, `Transpiler.Transpile`, `Algorithms.Qft`, `Qasm.Format`,
  `Counts.FromShots` and `Counts.GetExpectationValue`, and in Java the same with a small first letter. None in C# has an
  `Async` form, which [.NET's guidance][tap] keeps for what waits, not for what computes: `Task.Run` puts a call on
  another thread, as `CompletableFuture` does in Java.
- **Swift has initializers where others have `from_qasm`**: `QuantumCircuit(qasm:)`, `QuantumCircuit(contentsOfFile:)`,
  `SparsePauliOp([("ZZ", 1)])` and `Target(deviceConfig:)`. A circuit is a value, so it has no `copy`: `var other =
  circuit` is one. What may take long is `async`, the same functions as in JavaScript, and runs on a thread of its own.
- **C++ has the functions of Rust**, in the namespace `qrace`, with options that are plain structs. A circuit is
  copied when it is assigned or given by value, as a `std::vector` is, where Python's names share one.
- **Python has the functions of Rust**, with options as keywords, and names such as `"svg"` and `"linear"` as texts, as
  Qiskit has them. What adds to a circuit gives the circuit back, where Qiskit gives what was added, and a noise model
  is a dataclass, `NoiseModel(bit_flip=0.01)`.
- **Ruby has the functions of Rust as methods of the module `Qrace`**, with options as keywords, and names such as
  `:svg` and `:linear` as symbols. What adds to a circuit gives the circuit back, so that calls can follow one another,
  where Qiskit gives what was added.
- **Dart has the functions of Rust**, with options as named arguments. What adds to a circuit gives nothing back, as
  Dart's cascades add one thing after another. Dart has one method a name, so `measure` takes lists only. What may take
  long gives a future, the same functions as in JavaScript, and runs in an isolate of its own.
- **R has functions in place of classes**: `quantum_circuit(2)`, `sparse_pauli_op(c(ZZ = 1))` and `target(...)` make
  what Qiskit's classes of those names do, and `circuit$h(0)` is a method. A circuit is not copied when it is assigned,
  as most of R is, but shared, as in Python: `circuit$copy()` makes one that is apart. `simulate` is a method of R's own
  function of that name, so `shots` may be given as R's `nsim` too. Qubits are numbered from 0, as in Qiskit, though R
  counts from 1.
- **Go has the functions of Rust**, with options as a struct that comes last, or `nil`. A constructor is
  `NewQuantumCircuit`, `NewSparsePauliOp` or `NewTarget`, or says what it reads, as `QuantumCircuitFromQASM` does.
  `Measure` takes lists only, as in Dart. What adds to a circuit returns no error, but the circuit keeps the first one,
  and gives it wherever it is used: a check after every gate would hide the circuit, and one left out would run another
  circuit than was written. What may take long takes a `context.Context`, the same functions as in JavaScript.

[tap]: https://learn.microsoft.com/en-us/dotnet/standard/asynchronous-programming-patterns/implementing-the-task-based-asynchronous-pattern

## The simulator

The simulator runs a program on a state of its qubits, shot by shot: the evaluator walks the program, and
each gate, measurement and reset is done on the state as the program reaches it.

- **It is exact unless told otherwise.** Gates are their matrices. Noise is asked for, with a model.
- **It runs the whole language**, a loop on what is measured among it, which a controller cannot: a controller
  plays what its sequencers can, and a simulator has no such limit.
- **A state is a vector of 2ⁿ complex numbers**, 16 bytes each: 28 qubits take 4 GiB. A circuit that would not
  fit in memory is refused before it is run. Qubits that `simulate` finds unused are left out.
- **A Clifford circuit too large for a vector is kept as its stabilizers**, with no option to ask for it: what it counts
  is the same, and only the memory differs.
- **Random numbers come from a seed** the caller gives, so a test counts the same each time.
- **A circuit that measures only at its end is played once**, and every shot is drawn from the state it leaves.

qrace-control has a twin, and it is no replacement for this: it simulates pulses on a chip of transmons behind
emulated instruments, and needs a chip, a wiring, a device configuration and a hardware configuration. A circuit
is run on it to see what a device would give, and on qrace's simulator to see what the circuit is.

## Crates

One Cargo workspace. The folders of `crates/` say what each crate is for, and a crate is added when
something needs it:

| Folder | Crate | Does |
|---|---|---|
| `interface/rust` | `qrace` | The library, and its public Rust API |
| `interface/c` | `qrace-ffi` | The C ABI and its generated header |
| `interface/cli` | `qrace-sdk-cli` | The `qrace` command: draw, run, fit and format a program, and start the other components |
| `remote/stand-in` | `qrace-sdk-stand-in` | A stand-in for a server and its backend, for the tests of every language |

The library's parts are modules of its crate:

| Module | Does |
|---|---|
| `circuit` | A circuit, its registers and parameters, and the methods that build it |
| `evaluator` | What a program comes to: its instructions on numbered qubits |
| `algorithms` | Ready-made circuits |
| `simulator` | States as vectors and as stabilizers, gates on them, noise, counts, and gradients |
| `observables` | Pauli operators and what they are expected to measure |
| `transpiler` | A circuit fitted to a device |
| `remote` | Circuits sent to a backend as jobs, and what they measured |
| `diagram` | Circuits and results as text, SVG and LaTeX |

Of these users see `evaluator` by its name, and of the others what `lib.rs` shows. The simulator, the transpiler and
the diagrams call circuits, and not one another. The remote part calls circuits, and has the counts of a simulation
and the target of the transpiler, so that what a backend measured and what it is are the same types.

The features `control`, `twin` and `tuner` add the crates of the other components as modules of the same
names, so that one crate has all of qrace. None is on by default.

From qrace-control it uses the parser (`qasm`), the matrices and decompositions of gates (`gates`), the datasets
(`dataset`) and the error type. The transpiler also uses its reader of device configurations (`schedule`), so that
the two read a file alike. The rest of qrace-control is for tests and examples only.

## Other languages

- **A C ABI**, by qrace-control's rules: text, numbers and handles cross the boundary, every function returns a
  status code, the library frees what it allocates, and no panic crosses. Its functions are in
  [its reference](./reference/c.md).
- **Options are handles, with a function an option.** An option added later is one more function, so a
  program built against an older library goes on working.
- **Wrappers are generated, then finished by hand.** qrace-control's generator reads a C ABI and
  writes each language's low layer. A thin layer in the language's own idiom is written on top of it. A function
  added to the C ABI then reaches every language.
- **A wrapper runs what it was asked, or refuses.** An argument of another type, or an option there is none of, is an
  error that names it, and is never made into a number or left out. It is the error the language has for that, if it
  has one: C#'s `ArgumentOutOfRangeException`, Java's
  `IllegalArgumentException`, C++'s `std::invalid_argument` or the
  `RangeError` of Ruby and Dart, or Python's `OverflowError`, for a qubit below 0. R and Go have none: R stops with a
  plain error, and Go returns the one it has for what the library refuses.
- **A state is not listed as objects past 20 qubits** in a language that makes an object for each value: a million
  fit in its memory, and many more do not. The probabilities are an array of numbers for a state of any size, and one
  amplitude is asked for by its index.
- **The languages are chosen by how widely they are used**: first JavaScript and TypeScript, Java, and C#; then
  Python, C++, R, Go, Dart, Swift and Ruby. Kotlin and Scala use the Java package, and F# the C# one.

## Behaviour as a library

- **Calls block.** A long simulation is the caller's to put on a thread.
- **Only a provider uses the network**, and only with the server it is given and the backend that server names, through
  the proxy that the environment names, if any. It follows no redirect. The backend is sent the token of the job, and
  never that of the account. No token or key is printed.
- **A key signs and is never sent.** A provider of a backend itself signs each request with the caller's private key, as
  [qrace-runner](https://qrace-org.github.io/qrace-cloud/latest/runner/auth.html) wants it. The key stays
  in the library, so a frontend written in any language can leave the signing to it.
- **A circuit is changed by one thread at a time**, and read by any number of them while none changes it. Simulating
  holds no state between calls.
- **Errors are one type**, qrace-control's: a kind, a message, and the line and column of what a program is refused
  for.
- **qrace never takes over its host**: the library does not exit the process, print, install signal
  handlers, or keep global state. Only the `qrace` command prints.

## Testing

- **A program written is a program read**: what a circuit writes parses back to the same tree.
- **The simulator is checked two ways**: against matrices worked out apart from it for every gate, and against
  Qiskit Aer on fixtures. Python is needed to write the fixtures only.
- **What is written is what qrace-control converts**: its gates give the same unitary, up to a global phase.
- **Drawings are compared with text kept in the repository.**
- **Jobs are sent to a stand-in** for the server and its backend, over HTTP on the computer of the tests. Its private
  key, `crates/remote/stand-in/client_key.pem`, was made for the tests and opens nothing else.

## What it is built from

qrace is Apache-2.0.

- **qrace-control** (Apache-2.0): the OpenQASM 3 parser and printer, the gate maths and the error type.
- **ureq** (MIT or Apache-2.0) and **rustls** (Apache-2.0, ISC or MIT): HTTP and its encryption. Both are Rust, so a
  package needs no OpenSSL. **AWS-LC** (Apache-2.0 or ISC, and others), which rustls encrypts with, also signs.
- **Qiskit** (Apache-2.0): its names and the look of its drawings. No code is derived from it.

## Risks

- **Size**: Qiskit is the work of many people over many years. Its most used parts come first.
- **Two evaluators**: qrace-control converts a program to a schedule, and qrace evaluates it to instructions.
  They can come to differ on what a program means. Tests run both on the same programs.
- **Speed**: a simulator written to be read is slower than one written to be fast. Its inner loops are the one
  place where speed comes first.
