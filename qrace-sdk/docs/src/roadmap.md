# Roadmap

What is left to do. Development is a series of prototypes, each more capable than the last. A prototype is
working software: it runs end to end, has automated tests, is shown working, and is reviewed before the next.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. The design the
prototypes grow into is in [the design](./design.md).

## Prototype 1: a Bell pair in Rust and the terminal

- The documentation built with mdBook in the checks.
- The licence header looked for in `.c` and `.h` files by the checks, as it is in `.rs` and `.sh` files.

## Prototype 2: the whole language

- Arrays of more than one dimension, a slice of an array, an array given to a subroutine, and a member of
  bits a block declares: `b[0]`.
- Durations in `dt`, `stretch`, `durationof`, a gate or a `box` with a duration, and durations compared, divided by one
  another, in an array and looped over.
- `complex` values, the functions `popcount`, `rotl`, `rotr`, `real` and `imag`, a bit of an integer, and a
  measurement given to an integer.
- A `switch` on what is measured with more than 20 cases that are reached: it is written as an `if` in the
  `else` of the one before, and a program is read 64 levels deep.
- Externs, an `end` in a subroutine, and a parameter added to a circuit that is built: `rx(theta, 0)`.
- An `angle` kept within a turn, integers of 64 bits and more that wrap, and the size of an integer carried
  through an expression, which is now worked out in 64 bits and wraps when it is stored.
- An `input` as the size of a register, and one that is a duration, an array or a `complex`.
- The names of the gates of an included `stdgates.inc` kept from what a program declares, as the language
  has it: `int x;` is now accepted beside the gate `x`.
- Hardware qubits found in the syntax tree: a program is now written out as text for the parser to find them
  in, each time it is evaluated.
- A range that ends below its start, as `q[0:-1]`, checked against the language: it now names nothing.
- What a noisy circuit is expected to measure of an X or a Y, by turning its qubits before they are measured.
- Noise that differs from qubit to qubit and from gate to gate, and an error on both qubits of a gate at once.
- The simulator compared with Qiskit Aer on fixtures, which Python writes.
- The rest of Qiskit's methods of a `Statevector`: a state from a label, `evolve`, `sample_counts` and
  `measure`.
- An OpenQASM 2 program that includes files of its own, each converted as the program is.
- Comments kept by the parser and the printer, and `alq fmt --write` and `--check` with them.

## Prototype 3: JavaScript, C# and Java

- The C ABI for the instructions a program comes to, which `QuantumCircuit::evaluate` gives in Rust.
- A way to ask the loaded library its version, added to the generator and to both C ABIs together: a wrapper
  has the version as a constant, and the C ABI has no function for it.
- The generator of wrappers, in rfqontrol's repository, and one image with every language's tools.
- The package for Java, with its examples, built for Linux (x86_64 and arm64) and macOS (arm64), and passing the
  cases every wrapper does.
- The packages built in CI on all three systems: the jobs are there, and need the toolchain image in a registry,
  and runners for Linux on arm64 and for macOS.
- The packages on Linux with musl, as Alpine has, and with a glibc older than 2.35, as RHEL 9 has: only the function
  `hypot` needs 2.35, and nothing else more than 2.34.
- The memory of a state told to JavaScript's garbage collector, which frees one that nobody closed later than it
  would.

## Prototype 4: from a circuit to hardware

- One circuit run on the simulator and on rfqontrol's twin from the three languages, as it is from Rust.

## Prototype 5: algorithms and scale

- The ready-made circuits in the C ABI and in the languages with a package. They are in Rust only.
- Gradients in the C ABI and in the languages with a package.
- Gradients in one pass forth and one back, for a circuit with many parameters: the parameter shift rule runs a circuit
  twice or more for each gate a parameter turns.
- The loops over a state on several threads.
- What an operator is expected to measure of a Clifford circuit on many qubits.
- Circuits as LaTeX in the C ABI and in the languages with a package.

## Prototype 6: a public release

- Package names, registries and signed releases.
- The generated layer of the C# package made internal, so that nobody builds on `Alqontrol.Generated`, whose docs name
  rfqontrol. rfqontrol's generator needs an option for it.
- A documentation site with every example in every language.
- A tutorial that needs no quantum computing to follow.

## Prototype 7: more languages

- Python, C++, R, Go, Dart, Swift and Ruby.
- The same languages for rfqontrol, its twin and rfqontrol-tuner.

## Open questions

- How alqontrol depends on rfqontrol before either is published. A git dependency on one commit is assumed, as
  rfqontrol-tuner has.
- Whether Dart and Swift packages are built for phones in prototype 7, or after it: the library has to be built
  for iOS and Android first.
- Windows. Nothing is built for it or tested on it.

## Later

- A build for the browser, and a page to try circuits on.
- A language server for OpenQASM 3, for editors.
- Drawings in notebooks.
- An SVG drawing with a colour for each kind of gate, and a fold by the width of a page.
- Several runs side by side in one histogram, and probabilities in place of counts.
- PHP, MATLAB, Perl, Fortran, Julia and OCaml, each when someone needs it.
- Simulators on a GPU, and by tensor networks.
- Jobs on tergite and other remote backends.
- Error mitigation.
- QIR.
