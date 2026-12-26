# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions are
`{year}.{month}.{patch}`.

## [Unreleased]

### Added

- `alqontrol-ffi`: an `AlqSparsePauliOp` is a sum of Pauli strings, and `alq_statevector_expectation_value` and
  `alq_get_expectation_value_of_counts` say what it is expected to measure. Nothing in C gave it before.
- `alqontrol-ffi`: `alq_statevector_get_probabilities` says how likely each value of the qubits is, and
  `alq_statevector_num_qubits` how many they are. A C caller worked both out from the amplitudes before.
- `alqontrol-ffi`: `alq_simulation_options_set_noise` simulates with the noise of an `AlqNoiseModel`, which has
  a function for each kind of noise. A simulation from C had exact gates only before.
- `alqontrol-ffi`: `alq_draw_svg` draws a circuit as SVG and `alq_draw_histogram_svg` counts, each with options
  for its scale and its theme. A C caller could draw a circuit as text only, and counts not at all, before.
- `alqontrol-ffi`: `alq_quantum_circuit_delay` makes qubits wait, and `alq_quantum_circuit_depth`, `_size` and
  `_count_ops` say how large a circuit is. A C caller added a delay only by reading a program, and had no size.
- `alqontrol-ffi`: `alq_quantum_circuit_get_parameter_count` and `_get_parameter` name the parameters of a
  circuit, and `alq_quantum_circuit_assign_parameters` gives a circuit with values for them. A program with an
  `input` could be read from C and not run before.
- `alqontrol-ffi`: `alq_convert_qasm2` writes an OpenQASM 2 program as OpenQASM 3. A C caller could read such
  a program as a circuit, and not get its text converted, before.
- `alqontrol-ffi`: `alq_quantum_circuit_from_qasm_file` reads the circuit of a program in a file, with the
  files it includes. A C caller read the file itself before, and an `include` was refused.
- `alqontrol-ffi`: a C ABI with the generated header `alqontrol.h`, which builds a circuit, reads and writes it
  as OpenQASM 3, draws it, simulates it and formats a program. A function returns a status, and the last
  error's message, line and column are read on the thread that failed.
- `alqontrol`: `alq draw --svg` draws an SVG, and `alq run` prints JSON with `--json`, an SVG histogram with
  `--svg`, and takes noise as options. The command printed text only, with exact gates, before.
- `alqontrol`: a circuit has `delay`, and `depth`, `size` and `count_ops` of what its program comes to. Before,
  a delay was added only by reading a program, and nothing gave the size of a circuit.
- `alqontrol`: `draw_histogram_svg` draws the counts of a run as an SVG chart, a bar for each key, wider for
  more keys. Counts were a map to print only before.
- `alqontrol`: `draw_svg` draws a circuit as SVG for a page, with in each column what the text drawing has in
  it, in rows of 25 columns, for a light page or a dark one. A circuit was drawn as text only before.
- `alqontrol`: an OpenQASM 2 program is read wherever a program is, and `convert_qasm2` writes one as
  OpenQASM 3, with the gates of `qelib1.inc`. A program of version 2 was refused before.
- `alqontrol`: `SparsePauliOp` is a sum of Pauli strings, and a `Statevector` or the counts of a simulation
  give what it is expected to measure. Nothing gave an expectation value before.
- `alqontrol`: `SimulationOptions` has a `noise`: a `NoiseModel` of bit and phase flips, depolarizing,
  relaxation by T1 and T2 during gates and delays, and readout errors. A simulation was exact only before.
- `alqontrol`: a gate that only a `defcal` defines is refused in words that say so. It was refused as a gate
  with no name before.
- `alqontrol`: `QuantumCircuit::evaluate` gives what a circuit's program comes to, and `place_error` places
  a mistake in the text the circuit was read from. A caller evaluated the program itself before.
- `alqontrol`: `QuantumCircuit::from_qasm_file` reads a program with the files it includes, and `alq` reads
  its file so, with a mistake in an included file told by its file, line and column. An `include` of a file
  other than `stdgates.inc` was refused before.
- `alqontrol`: the `input`s of a program are the parameters of its circuit, given values by
  `assign_parameters` or `--input name=value` of `alq`, and an `output` is evaluated. A program with either
  was refused before.
- `alqontrol`: arrays of one dimension are evaluated: declared, read and given at an index, looped over, and
  counted by `sizeof`. An array was refused before.
- `alqontrol`: aliases (`let`), durations and `delay` are evaluated, and a delay is drawn as a box. They were
  refused before.
- `alqontrol`: subroutines are evaluated: `def`, its calls and `return`, with values and qubits as arguments.
  A program with a `def` was refused before.
- `alqontrol`: bits declared in a block are evaluated, and measured into in a run. They were refused before.
- `alqontrol`: gates under `inv`, `pow`, `ctrl` and `negctrl` are evaluated, simulated and drawn, an open
  control as `o`. A gate with a modifier was refused before.
- `alqontrol::simulate` runs programs whose gates depend on what they measure: an `if`, a `while` or a `switch`
  on a measured bit, which were refused before. Bits can be given values (`c[0] = 1;`), and `switch` is
  evaluated.
- The `alq` command: `alq draw`, `alq run` and `alq fmt` draw, simulate and format the OpenQASM 3 program of a
  file, or of what is piped in. `alqontrol::format_qasm` formats a program from Rust.
- `alqontrol::draw` draws a circuit as text for a terminal, as Qiskit draws one, and folds a circuit wider than
  80 characters onto further lines.
- `alqontrol::simulate` runs a circuit shot by shot on a state vector with exact gates and gives its counts,
  keyed as Qiskit keys them, the same for the same seed. `get_statevector` gives the state a circuit leaves.
- `alqontrol-circuit`: a `QuantumCircuit` is built with Qiskit's methods (`h`, `cx`, `rz`, `measure`,
  `measure_all`, `reset`, `barrier` and the other gates of `stdgates.inc`), written as OpenQASM 3 with `to_qasm`
  and read with `from_qasm`, which keeps all of a program.
- `alqontrol-evaluator`: `evaluate` gives the gates, measurements, resets and barriers a program does, on
  numbered qubits and bits, with its loops run and its gate definitions opened. `get_registers` reads the
  qubits and bits it declares.
- The design, the roadmap, `CONTRIBUTING.md` and `AGENTS.md`.

### Changed

- `alqontrol`: `get_statevector` gives a `Statevector`, whose `amplitudes` are what it gave before.
- `alqontrol`: an `int[n]` and a `uint[n]` wrap around as `n` bits do. They held any 64-bit number before.
- `alqontrol-simulator`: `simulate` and `get_statevector` take a program and run it. They took its
  evaluation before, which a program that branches on what it measures has none of.
- `alqontrol-evaluator`: an `Instruction` may be a `Delay` or a `SetClbit`, and a `Gate` has `open_controls`.
  Code that matches every instruction, or builds a gate, names them now.

### Fixed

- `alqontrol`: a circuit refuses more than 65536 qubits or bits, `alqontrol_evaluator::MAX_REGISTER_MEMBERS`,
  and `QuantumCircuit::new` gives a result to say so. A register of any size was taken before, and the count
  of qubits could wrap round.
