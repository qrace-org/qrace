# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions are
`{year}.{month}.{patch}`.

## [Unreleased]

### Added

- `qrace <component>` starts another component of qrace, as `qrace backend` does `qrace-backend`, and `qrace help`,
  `qrace completions` and `qrace manual` print or write the help, a shell's completions and the pages of the manual.
- Python: the wheel holds the `qrace` command, and the extras `qrace[control]`, `[tuner]`, `[backend]` and `[all]` install
  the other components.
- `qrace` and every language: circuits are sent as jobs to the backends of a Tergite server at any URL, this
  computer's too, with `Provider`, `Backend` and `Job`. A circuit left the library only as text.
- `qrace` and every language: `Provider::with_key` sends jobs straight to a backend that has the caller's public
  key, and `provider.for_user` for the caller's own users. Jobs needed a frontend.
- `qrace-ffi`: `QRACE_CONNECTION_ERROR`, `QRACE_TIMEOUT` and `QRACE_BACKEND_ERROR`, and a kind of error for each in every
  language. Only a provider and what comes from it give them.
- `qrace-ffi`: `qrace_statevector_get_memory_size` gives how many bytes a state takes, and JavaScript's garbage
  collector is told of them. States that nobody closed piled up: sixty of 20 qubits took 1 GiB, and take a quarter now.
- `qrace` and every language: an `input` that is an array or a `complex` is given its values, as the parameters
  `a[0]` or `real(z)`, and one may be the size of a register. Both were refused.
- `qrace`: `uint[64]`, and `bit[64]` in a block, are evaluated. They were refused.
- `qrace`: `let` gives another name to bits a block declares, `let low = b[0:1];`. It was refused.
- `qrace-ffi`: `qrace_get_version` gives the version of the library that is loaded. A program knew only the one it was
  built with.
- Every language: `instructions` lists what a circuit does, each gate, measurement and wait, and the blocks of an `if`.
  A program could only read the text of a circuit.
- `qrace`: an OpenQASM 2 program in a file includes files of its own. It was refused.
- `qrace-ffi`: the instructions a circuit comes to, `qrace_quantum_circuit_get_instructions`, each with its name,
  angles, qubits and bits. Only the Rust API gave them.
- `Instruction` has `name`, `params`, `qubits` and `clbits`. Each kind of instruction had to be told apart for them.
- `qrace`: `append_expressions` adds a gate with parameters in its angles, `2 * theta`. A circuit had parameters
  only if it was read from a program.
- Every language: an angle may be the text of an expression with parameters in it, `"2 * theta"`: `rx` takes it, or
  `append_expressions`. It was a number.
- `qrace-ffi` and every language: noise of some gates or qubits, and an error on both qubits of a gate. A program
  had to be in Rust to ask for them.
- `NoiseModel`: `local` gives some gates or qubits noise of their own, and `depolarizing_pair` is an error on both
  qubits of a gate. Every qubit and every gate had the same noise, and an error was on one qubit.
- `qrace`: qubits are measured into an integer and a `bool`, in a run: `uint[2] n = measure q;`. It was refused.
- `qrace`: `complex` values, `real`, `imag` and an `int[64]` are evaluated. They were refused.
- `qrace`: an `input duration` is given its value, in seconds. It was refused.
- `qrace`: an `end` in a subroutine ends the program. It was refused.
- `qrace`: a `switch` on what is measured has as many cases as its bits have values. More than 20 were refused.
- Every package and the C ABI: a `Statevector` is made from a label, evolved by a circuit, sampled and measured. Only
  the Rust API had that.
- `qrace`: a `Statevector` is made from a label, and has `evolve`, `sample_counts` and `measure`. A state came from
  a circuit only, and was read and not measured.
- Every package, and `qrace_estimate_expectation_value` in the C ABI, has what an observable is expected to measure on
  noisy qubits. Only the Rust API had it.
- `estimate_expectation_value`: what an operator is expected to measure on noisy qubits, or after a circuit that
  measures as it goes. It took a simulation for each basis before, with gates that turn the qubits.
- `qrace-sdk-cli`: `qrace fmt --write` writes programs back to their files, and `--check` names those that are not
  formatted. A program could only be printed.
- Documentation: a [tutorial](./docs/src/tutorial.md) that needs no physics, with each program in the language a reader
  picks. There was nothing for one who does not know what a qubit is.
- `bindings/cpp`: CMake finds the package, with `find_package(qrace)` and the target `qrace::qrace`. Only
  pkg-config did.
- `qrace`: `popcount`, `rotl` and `rotr` are evaluated. They were refused.
- `qrace`: a bit of an `int[n]`, a `uint[n]` or the bits a block declares is read, given a value and measured into:
  `b[0] = measure q;`. It was refused.
- `qrace`: a subroutine takes arrays, `readonly` or `mutable`. A program with such a call was refused.
- `qrace`: arrays of several dimensions are evaluated, and so is a part of an array, such as a row or `a[0:2]`,
  read, looped over or given values. Both were refused.
- `qrace`: durations are compared, divided by one another, kept in arrays, looped over, and given to and returned
  from subroutines. A program that did was refused.
- `bindings/go`: a package for Go 1.24 or later, which builds, draws, simulates and fits circuits with Qiskit's names.
  Go had only the generated layer, which is the C ABI as it is.
- `bindings/go`: the generated low layer of Go, over cgo, for a package to be built on. A Go program had to call the C
  ABI and free each handle.
- `bindings/python`: a package for Python 3.10 or later, which builds, draws, simulates and fits circuits with Qiskit's
  names, and needs no Qiskit. Python had only the generated layer, which is the C ABI as it is.
- `bindings/python`: the generated low layer of Python, over ctypes. A Python program had to declare each function of
  the C ABI itself.
- `bindings/r`: a package for R 4.3 or later on Linux, which builds, draws, simulates and fits circuits with Qiskit's
  names. R had only the generated layer, which is the C ABI as it is.
- `bindings/r`: the generated low layer of R, for a package to be compiled with. R calls C only through functions made
  for it, which there were none of.
- `bindings/dart`: a package for Dart 3.8 or later, which builds, draws, simulates and fits circuits with Qiskit's
  names, the long calls off the event loop. Dart had only the generated layer, which is the C ABI as it is.
- `bindings/dart`: the generated low layer of Dart, over `dart:ffi`. A Dart program had to declare each function of
  the C ABI itself.
- `bindings/ruby`: a package for Ruby 3.2 or later, which builds, draws, simulates and fits circuits with Qiskit's
  names. Ruby had only the generated layer, which is the C ABI as it is.
- `bindings/ruby`: the generated low layer of Ruby, over fiddle. A Ruby program had to declare each function of the C
  ABI itself.
- `bindings/swift`: a package for Swift 6, which builds, draws, simulates and fits circuits with Qiskit's names, as
  values that tasks may share. A Swift program had to call the C ABI and free each handle.
- `bindings/swift`: the generated low layer of Swift, for a package to be compiled over it. Swift had only the C ABI,
  whose memory a program frees by hand.
- `bindings/cpp`: a package for C++17, which builds, draws, simulates and fits circuits with Qiskit's names, and frees
  what it takes by itself. A C++ program had to call the C ABI and free each handle.
- `bindings/cpp`: the generated low layer of C++, as headers for C++17. C++ had only the C ABI, whose memory a program
  frees by hand.
- `bindings/java`: `Simulator.getExpectationValue` gives what an observable is expected to measure of a circuit, even
  one of Clifford gates on 10,000 qubits. Only a state could be asked, which has at most 28.
- `bindings/java`: `circuit.drawLatex()` gives a circuit as LaTeX, for a paper. It was drawn as text and as SVG only.
- `bindings/java`: `Simulator.getGradient` gives how fast an expectation value grows with each parameter of a circuit. A
  program had to work out a rough slope from values close together.
- `bindings/java`: `Algorithms` makes the ready-made circuits, from `Algorithms.qft` to `Algorithms.prepareState`. Each
  was written gate by gate, or as OpenQASM, before.
- `bindings/csharp`: `Simulator.GetExpectationValue` gives what an observable is expected to measure of a circuit, even
  one of Clifford gates on 10,000 qubits. Only a state could be asked, which has at most 28.
- `bindings/csharp`: `circuit.DrawLatex()` gives a circuit as LaTeX, for a paper. It was drawn as text and as SVG only.
- `bindings/csharp`: `Simulator.GetGradient` gives how fast an expectation value grows with each parameter of a circuit.
  A program had to work out a rough slope from values close together.
- `bindings/csharp`: `Algorithms` makes the ready-made circuits, from `Algorithms.Qft` to `Algorithms.PrepareState`.
  Each was written gate by gate, or as OpenQASM, before.
- `bindings/javascript`: `getExpectationValue` gives what an observable is expected to measure of a circuit, even one of
  Clifford gates on 10,000 qubits. Only a state could be asked, which has at most 28.
- `bindings/javascript`: `circuit.draw('latex')` gives a circuit as LaTeX, for a paper. It was drawn as text and as SVG
  only.
- `bindings/javascript`: `getGradient` gives how fast an expectation value grows with each parameter of a circuit, on
  another thread. A program had to work out a rough slope from values close together.
- `bindings/javascript`: `qft`, `groverOperator`, `realAmplitudes`, `prepareState` and the other ready-made circuits.
  Each was written gate by gate, or as OpenQASM, before.
- `qrace-ffi`: `qrace_get_expectation_value` gives what an observable is expected to measure of a circuit, even one of
  Clifford gates on 10,000 qubits. Only a state could be asked, which has at most 28.
- `qrace-ffi`: `qrace_draw_latex` draws a circuit as LaTeX. It could be drawn so from Rust and from a terminal only
  before.
- `qrace-ffi`: `qrace_get_gradient` gives how fast an expectation value grows with each parameter of a circuit, and
  `qrace_sparse_pauli_op_copy` an observable for a thread of its own. Both could be had from Rust only before.
- `qrace-ffi`: the C ABI makes the ready-made circuits, from `qrace_qft` to `qrace_prepare_state`. They could be reached
  from Rust only before.
- `bindings/java`: a circuit runs on a Qblox cluster or the twin from Java, with qrace-control's own package, and Running on
  hardware shows how. It took Rust before.
- `bindings/csharp`: a circuit runs on a Qblox cluster or the twin from C#, with qrace-control's own package, and Running on
  hardware shows how. It took Rust before.
- `bindings/javascript`: a circuit runs on a Qblox cluster or the twin from JavaScript, with qrace-control's own package,
  and Running on hardware shows how. It took Rust before, as qrace-control had no such package.
- `qrace`: `get_expectation_value` gives what an operator is expected to measure of a circuit, even one
  of Clifford gates on 10,000 qubits. It was asked of a state, which has at most 28.
- `qrace`: A `SparsePauliOp` may be on up to 10,000 qubits, so that the counts of a large Clifford circuit have the
  mean of one. More than 64 qubits were refused.
- `qrace`: `draw_latex`, and `qrace draw --latex`, give a circuit as LaTeX that the package quantikz draws. A figure
  for a paper was an SVG, or written by hand.
- `qrace`: `simulate` runs a circuit of Clifford gates on up to 10,000 qubits, by its stabilizers. One that used
  more than `max_qubits` was `Unsupported`.
- `qrace`: `get_gradient` gives how fast an expectation value grows with each parameter of a circuit, from one pass
  forward and one back. A program had to work out a rough slope from values close together.
- `qrace`: `adder` and `multiplier` give the circuits that add and multiply the numbers in registers of qubits. Each
  was written gate by gate before.
- `qrace`: `prepare_state` gives the circuit that makes a state of given amplitudes. A program had to work out its
  gates before.
- `qrace`: `real_amplitudes`, `efficient_su2` and `qaoa_ansatz` give the circuits that VQE and QAOA vary, with
  their angles as parameters. Each was written gate by gate, or as OpenQASM, before.
- `qrace`: `grover_oracle`, `grover_operator` and `optimal_num_iterations` give the circuits of Grover's search
  and how often to repeat them. Each was written gate by gate before.
- `qrace`: `qft` and `phase_estimation` give the circuits of the Fourier transform and of phase estimation. Each
  was written gate by gate before.
- `qrace`: a circuit with an `if` or a `switch` on what it measures is drawn, as text and as SVG, with its
  condition and both sides. It was `Unsupported` before.
- `bindings/csharp`: a package for .NET 8 and later that builds, draws and simulates circuits with Qiskit's names, as
  `MeasureAll`, fits them to a device and counts what it measured. A C# program had to declare the C ABI by hand
  before.
- `bindings/java`: a package for Java 22 and later that builds, draws and simulates circuits with Qiskit's names, as
  `measureAll`, fits them to a device and counts what it measured. A Java program had to declare the C ABI by hand
  before.
- `bindings/javascript`: a package for Node, with types for TypeScript, that builds, draws and simulates circuits
  with Qiskit's names, as `measureAll`, fits them to a device and counts what it measured. A JavaScript program had
  no way to call the library before.
- `qrace`: `transpile` fits a circuit with an `if` or a `switch` on what it measures. It was `Unsupported`
  before.
- `qrace`: a circuit with an `if` or a `switch` on what it measures is evaluated, to a `Branch` with both
  sides, so it can be counted, composed and written out. It was `Unsupported` before.
- `qrace-ffi`: the C ABI composes, undoes, controls and repeats circuits, fits them to a device, and counts
  what the device measured. They could be reached from Rust only before.
- `qrace`: `compose`, `inverse`, `control` and `power` make a circuit of others. Each was written gate by gate
  before.
- `qrace`: `get_counts_of_shots` counts what qrace-control measured, with the keys a simulation counts under.
  The bits of a run on hardware came one by one before.
- `qrace`: `transpile` starts a circuit with a reset of the qubits it uses, unless `should_reset_qubits` is
  false. A device starts a shot with them as the last one left them.
- `qrace`: `get_statevector` takes a circuit that resets qubits before it uses them. Any reset was refused
  before.
- `qrace`: `qrace transpile` fits a program to a device configuration of qrace-control, and prints it, with the
  resets at its start unless `--no-reset` is given. Only a program in Rust could do it before.
- `qrace`: `Target::from_device_config` reads the qubits and couplings of a device configuration of
  qrace-control, those that are calibrated. A `Target` is built by hand otherwise.
- `qrace`: `transpile` fits a circuit to the gates and couplings of a `Target`, with swaps where qubits that
  meet are apart, and says where each qubit is. A circuit for a device was rewritten by hand before.
- `qrace-ffi`: a C ABI with the generated header `qrace.h`, for circuits, OpenQASM, drawings,
  simulation with noise, parameters and observables. qrace could be used from Rust only before.
- `qrace`: `QuantumCircuit::from_evaluation` writes the instructions a program comes to as a circuit again.
  They could be read, simulated and drawn only before.
- `qrace`: `qrace draw --svg` draws an SVG, and `qrace run` prints JSON with `--json`, an SVG histogram with
  `--svg`, and takes noise as options. The command printed text only, with exact gates, before.
- `qrace`: a circuit has `delay`, and `depth`, `size` and `count_ops` of what its program comes to. Before,
  a delay was added only by reading a program, and nothing gave the size of a circuit.
- `qrace`: `draw_histogram_svg` draws the counts of a run as an SVG chart, a bar for each key, wider for
  more keys. Counts were a map to print only before.
- `qrace`: `draw_svg` draws a circuit as SVG for a page, with in each column what the text drawing has in
  it, in rows of 25 columns, for a light page or a dark one. A circuit was drawn as text only before.
- `qrace`: an OpenQASM 2 program is read wherever a program is, and `convert_qasm2` writes one as
  OpenQASM 3, with the gates of `qelib1.inc`. A program of version 2 was refused before.
- `qrace`: `SparsePauliOp` is a sum of Pauli strings, and a `Statevector` or the counts of a simulation
  give what it is expected to measure. Nothing gave an expectation value before.
- `qrace`: `SimulationOptions` has a `noise`: a `NoiseModel` of bit and phase flips, depolarizing,
  relaxation by T1 and T2 during gates and delays, and readout errors. A simulation was exact only before.
- `qrace`: a gate that only a `defcal` defines is refused in words that say so. It was refused as a gate
  with no name before.
- `qrace`: `QuantumCircuit::evaluate` gives what a circuit's program comes to, and `place_error` places
  a mistake in the text the circuit was read from. A caller evaluated the program itself before.
- `qrace`: `QuantumCircuit::from_qasm_file` reads a program with the files it includes, and `qrace` reads
  its file so, with a mistake in an included file told by its file, line and column. An `include` of a file
  other than `stdgates.inc` was refused before.
- `qrace`: the `input`s of a program are the parameters of its circuit, given values by
  `assign_parameters` or `--input name=value` of `qrace`, and an `output` is evaluated. A program with either
  was refused before.
- `qrace`: arrays of one dimension are evaluated: declared, read and given at an index, looped over, and
  counted by `sizeof`. An array was refused before.
- `qrace`: aliases (`let`), durations and `delay` are evaluated, and a delay is drawn as a box. They were
  refused before.
- `qrace`: subroutines are evaluated: `def`, its calls and `return`, with values and qubits as arguments.
  A program with a `def` was refused before.
- `qrace`: bits declared in a block are evaluated, and measured into in a run. They were refused before.
- `qrace`: gates under `inv`, `pow`, `ctrl` and `negctrl` are evaluated, simulated and drawn, an open
  control as `o`. A gate with a modifier was refused before.
- `qrace_sdk::simulate` runs programs whose gates depend on what they measure: an `if`, a `while` or a `switch`
  on a measured bit, which were refused before. Bits can be given values (`c[0] = 1;`), and `switch` is
  evaluated.
- The `qrace` command: `qrace draw`, `qrace run` and `qrace fmt` draw, simulate and format the OpenQASM 3 program of a
  file, or of what is piped in. `qrace_sdk::format_qasm` formats a program from Rust.
- `qrace_sdk::draw` draws a circuit as text for a terminal, as Qiskit draws one, and folds a circuit wider than
  80 characters onto further lines.
- `qrace_sdk::simulate` runs a circuit shot by shot on a state vector with exact gates and gives its counts,
  keyed as Qiskit keys them, the same for the same seed. `get_statevector` gives the state a circuit leaves.
- `qrace-sdk-circuit`: a `QuantumCircuit` is built with Qiskit's methods (`h`, `cx`, `rz`, `measure`,
  `measure_all`, `reset`, `barrier` and the other gates of `stdgates.inc`), written as OpenQASM 3 with `to_qasm`
  and read with `from_qasm`, which keeps all of a program.
- `qrace-sdk-evaluator`: `evaluate` gives the gates, measurements, resets and barriers a program does, on
  numbered qubits and bits, with its loops run and its gate definitions opened. `get_registers` reads the
  qubits and bits it declares.
- The design, the roadmap, `CONTRIBUTING.md` and `AGENTS.md`.

### Changed

- JavaScript: a long call runs on a thread of its own and waits its turn for a handle in a queue, and a handle is freed
  off the event loop. As many run at once as there are processors, at least four, and `UV_THREADPOOL_SIZE` has no say.
- Every language: the packages on Linux need glibc 2.34, as RHEL 9 has. They needed 2.35.
- `qrace`: a sized integer keeps its size through an expression: two `uint[8]` that are 200 and 100 add up to
  44. The sum was 300 until it was stored.
- `qrace`: a program is worked out up to three times faster, as its gates are not written out as text to find
  hardware qubits in.
- `count_ops` counts a gate with open controls by a name of its own, as Qiskit does: `cx_o0` for `negctrl @ x`. It was
  counted as a `cx`.
- C#: the generated layer, `Qrace.Generated`, is internal. A program could build on it, and break when it changed.
- `qrace`: `NoiseModel` is cloned and no longer copied, since it has a list.
- `qrace`: an `angle` is kept from 0 up to a turn, and one with a size at a step of it, as OpenQASM says. It was a
  float of any size, so that `a < pi` was true of an angle below 0.
- `qrace`: a gradient where an `input angle` is 0 is refused if a gate jumps there, as `crx` does from a whole turn
  to 0. It was given, as an angle went on below 0.
- `qrace`: a program that includes `stdgates.inc` may not declare the name of one of its gates, as `int x;` does.
  Such a program was accepted here and refused by other tools.
- `format_qasm` in every language, and `qrace fmt`, keep the comments of a program, and a blank line where it has any.
  They were lost.
- `bindings/csharp`, `bindings/java`: several threads may read one state, observable or target at the same time, as the
  generated layer of `bindings/javascript` allows too. A call on one waited until the one before was done.
- `bindings/swift`: as many long calls run at once as there are cores, and the rest wait for their turn, or until
  their task is cancelled. Each ran at once: 400 states of 17 qubits took 265 threads and 618 MB.
- `qrace`: it is built with a later qrace-control, whose generator of wrappers writes an array of structs so that Swift
  takes it, and is told which handles threads may share. The Swift of the one before did not compile.
- `qrace-ffi`: `QraceTheme` and `QraceEntanglement` are plain enums in `qrace.h`. Swift found two types under
  each name, an enum and a number, and refused both.
- `qrace-ffi`: several threads may read one handle at the same time, such as a circuit that each simulates. The
  reference asked for one thread at a time, though nothing changes a handle that is read.
- `qrace`: it is built with a later qrace-control, whose generator of wrappers writes C++ and Swift too. The one before
  wrote C#, Java and JavaScript only.
- `qrace`: `simulate`, `get_statevector` and `get_gradient` work on a state of 19 qubits or more on every core. They
  took one, and a gate on 22 qubits is 5 times as fast.
- `qrace`: `simulate` leaves out the qubits a circuit does not use, so one fitted to a large device runs. Every
  qubit counted towards `max_qubits` before.
- `qrace`: `simulate` reads a program with an `if` on what it measures once, not for every shot, unless it is long
  for its shots. A seed may count such a program, or one with a `delay` on an unused qubit, in another way than before.
- `qrace`: `assign_parameters` takes a time that grows with the parameters and not with their square: 66,666 of
  them took 10 s.
- `qrace`: `get_statevector` gives a `Statevector`, whose `amplitudes` are what it gave before.
- `qrace`: an `int[n]` and a `uint[n]` wrap around as `n` bits do. They held any 64-bit number before.
- `qrace-sdk-simulator`: `simulate` and `get_statevector` take a program and run it. They took its
  evaluation before, which a program that branches on what it measures has none of.
- `qrace-sdk-evaluator`: an `Instruction` may be a `Delay` or a `SetClbit`, and a `Gate` has `open_controls`.
  Code that matches every instruction, or builds a gate, names them now.

### Fixed

- JavaScript: a TypeScript project that checks the types of its packages takes the installed package. Two of its files
  named a file that the package has not.
- `qrace-sdk-cli`: `qrace fmt` keeps an `else` whose braces hold only a comment. It left the `else` out.
- `qrace`: an OpenQASM 2 program with both `qreg p[1];` and `qreg p_[1];` is converted. The two were given
  one name.
- `qrace`: a register named as a gate of `stdgates.inc`, and an angle that names a qubit register, are
  refused when they are added. The circuit failed only when it was evaluated.
- `qrace-sdk-cli`: `qrace fmt` names every file that has a mistake or cannot be written. It stopped at the first.
- `qrace`: `popcount(uint[f()](x))`, and `rotl` and `rotr` of such a cast, call `f` once. It was called twice.
- `bindings/r`: the package names nobody but its authors. It had the login name of whoever built it.
- `bindings/cpp`, `bindings/dart`, `bindings/go`, `bindings/swift`: an archive packed on macOS has the files of the
  package alone. On Linux, a file `._name` came out of it beside each of them.
- `bindings/cpp`, `bindings/dart`, `bindings/swift`: the archive of the package names no user or group. It had the login
  name of whoever built it on every file.
- `qrace`: an index's range counts from the end where it is below zero: `q[0:-1]` is every member of `q`, and was
  none.
- `bindings/r`: a date, or another number with a class, is refused where a number is expected:
  `circuit$measure(as.Date("1970-01-02"), 0)` measured qubit 1.
- `bindings/swift`, `bindings/cpp`: a state of no qubits has the probability of its one value under the key `0`, as in
  every other language. The key was empty.
- `qrace`: `get_expectation_value_of_counts` takes counts whose sum is above the largest `u64`. The sum wrapped
  round, and the value was wrong.
- `bindings/cpp`: a character is not taken for a number: `h('1')` does not compile, nor `h(u8'1')` in C++20. It was a
  gate on qubit 49.
- `bindings/cpp`: `grover_operator` refuses a state preparation that was moved from with an `Error`, as every other call
  does. It threw a `std::invalid_argument`.
- `bindings/java`: two class loaders can open the library of one jar at once, as two web applications do. If one was
  closed meanwhile, the other failed with `IOException: Stream closed`.
- `qrace`: a circuit refuses more than 65536 qubits or bits, `qrace_sdk_evaluator::MAX_REGISTER_MEMBERS`,
  and `QuantumCircuit::new` gives a result to say so. A register of any size was taken before, and the count
  of qubits could wrap round.
