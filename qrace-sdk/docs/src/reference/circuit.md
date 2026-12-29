# Circuits

A `QuantumCircuit` is an OpenQASM 3 program and the methods that add to it. The names and the order of
arguments are Qiskit's.

```rust
use qrace_sdk_circuit::QuantumCircuit;

let mut circuit = QuantumCircuit::new(2, 2)?;
circuit.h(0)?;
circuit.cx(0, 1)?;
circuit.measure(0, 0)?;
circuit.measure(1, 1)?;
println!("{}", circuit.to_qasm());
```

```text
OPENQASM 3.0;
include "stdgates.inc";
qubit[2] q;
bit[2] c;
h q[0];
cx q[0], q[1];
c[0] = measure q[0];
c[1] = measure q[1];
```

## Making one

| | |
|---|---|
| `QuantumCircuit::new(num_qubits, num_clbits)` | Qubits in a register `q` and bits in a register `c`. A circuit has 65536 of each at most |
| `QuantumCircuit::from_qasm(text)` | The circuit a program is |
| `QuantumCircuit::from_program(tree)` | The circuit a syntax tree of qrace-control's parser is |
| `add_quantum_register(size, name)`, `add_classical_register(size, name)` | More qubits or bits, numbered after those there are |

A program that is read is kept whole: its loops, its gate definitions, its `cal` and `defcal` blocks. What is
added goes at its end, and `to_qasm` writes all of it. Comments are not kept, as the syntax tree has none: [`qrace fmt`](cli.md#qrace-fmt) keeps them.

A program in a file is read with `QuantumCircuit::from_qasm_file(path)`. A file it includes, other than
`stdgates.inc`, is read from beside it, and its statements take the place of the `include`: the circuit then
holds all of the program, and `to_qasm` writes it as one file. A mistake in an included file is told at the
`include`, with the file's name and the line and column in it, whether it is found when the file is read or
when the circuit is run.

`evaluate()` gives the instructions the program comes to, as [the evaluator](evaluation.md) does, with a
mistake placed so. `place_error(error)` places one from a function that was given `get_program()`.

`from_evaluation(&evaluation)` goes the other way: the circuit of such instructions one after the other, with
no loop, variable or gate definition. A gate that `stdgates.inc` has is written by its name, and any other as a
`U` or a `swap` with controls.

### OpenQASM 2

A program that starts with `OPENQASM 2.0;` is read by the same functions, and is OpenQASM 3 from then on:
`to_qasm` writes it as OpenQASM 3. `convert_qasm2` gives the converted text alone.

OpenQASM 3 keeps `qreg`, `creg`, `measure q -> c` and an `if` on a register, so little is changed, and each
change is made where it is in the text: a mistake is told at the line and column it has in the OpenQASM 2
program.

| OpenQASM 2 | OpenQASM 3 |
|---|---|
| `OPENQASM 2.0;` | `OPENQASM 3.0;` |
| `include "qelib1.inc";` | `include "stdgates.inc";` and a definition of each gate below that the program uses |
| `2^3`, `ln(2)` | `2.0**3.0`, `log(2.0)` |
| A whole number among the angles of a gate: `rx(1/2)` | A float, `rx(1.0/2.0)`: a half, where OpenQASM 3 divides whole numbers to 0 |
| A name OpenQASM 3 keeps for itself: `input` | The name with `_` added: `input_` |
| `phase` and `cphase`, which are gates of `stdgates.inc` and not of `qelib1.inc` | The program's own, with `_` added: `cphase_` |
| A register or a gate that a program with `qelib1.inc` names as a gate of `stdgates.inc`: `qreg p[2];` | The name with `_` added: `p_`, and a `p_` of the program becomes `p__` |

- **The gates of `qelib1.inc` that `stdgates.inc` lacks** are defined in the program: `u0`, `u`, `sxdg`,
  `cu1`, `cu3`, `csx`, `rxx`, `rzz`, `rccx`, `rc3x`, `c3x`, `c3sqrtx` and `c4x`. One the program defines
  itself is left to it.
- **A register named as one of those gates is refused**, as `qreg u[2];` is: the program then has a gate of
  the name.
- **A gate may differ by a phase of the whole state**, which no measurement sees: the `U` and the `rz` of the
  two languages are not the same matrices.
- **An `opaque` gate is refused** as `Unsupported`: nothing says what it does.
- **A file other than `qelib1.inc` is included** by a program that is read from a file, and converted with it. In the
  text of a program there is nowhere to look for one, and it is refused as `Unsupported`.

## Qubits and bits

A qubit is a number, counted from 0 in the order the program declares its qubits, and a bit likewise. In a
program that names hardware qubits those come first: `$3` is qubit 3. `qregs()` and `cregs()` give the
registers, and `num_qubits()` and `num_clbits()` how many there are.

## Gates

Angles are in radians and come first, then controls, then targets.

| Methods | Arguments |
|---|---|
| `h`, `x`, `y`, `z`, `s`, `sdg`, `t`, `tdg`, `sx`, `id` | `qubit` |
| `p`, `rx`, `ry`, `rz` | `theta`, `qubit` |
| `u` | `theta`, `phi`, `lam`, `qubit` |
| `cx`, `cy`, `cz`, `ch` | `control`, `target` |
| `cp`, `crx`, `cry`, `crz` | `theta`, `control`, `target` |
| `cu` | `theta`, `phi`, `lam`, `gamma`, `control`, `target` |
| `swap` | `qubit1`, `qubit2` |
| `ccx` | `control1`, `control2`, `target` |
| `cswap` | `control`, `target1`, `target2` |

`append(name, params, qubits)` applies a gate by its name: any of the above, the older names of `stdgates.inc`
(`u1`, `u2`, `u3`, `phase`, `cphase`, `CX`), or a gate the program defines.

`u` writes OpenQASM's `U`, which has a phase of half of `theta` more than Qiskit's `u`. No measurement shows
it.

## Measuring

| | |
|---|---|
| `measure(qubit, clbit)` | Measures a qubit into a bit |
| `measure_all()` | Measures every qubit into a new register `meas`, after a barrier |
| `reset(qubit)` | Puts a qubit back to 0 |
| `barrier(qubits)` | A barrier on these qubits, or on all of them if none is given |
| `delay(duration, qubits, unit)` | Makes these qubits wait, or all of them if none is given. The unit is `ns`, `us`, `ms` or `s` |

## Circuits of circuits

Each gives a new circuit, and leaves those it is made of as they are.

| | |
|---|---|
| `compose(other, qubits, clbits)` | This circuit with another after it. Its qubit `n` is the `n`th of `qubits`, and its bit `n` the `n`th of `clbits`. With none given, they are the first of this circuit's |
| `inverse()` | The circuit that undoes this one: the inverse of each gate, the last first |
| `control(num_ctrl_qubits)` | The circuit done only where that many more qubits are all 1. They are the first qubits of the new circuit, in a register `control` |
| `power(exponent)` | The circuit done that many times, or its inverse if the exponent is below 0 |

```rust
let mut turn = QuantumCircuit::new(1, 0)?;
turn.p(0.5, 0)?;
let mut circuit = QuantumCircuit::new(2, 0)?;
circuit.h(0)?;
let circuit = circuit.compose(&turn.power(4)?.control(1)?, &[], &[])?;  // four cp(0.5) q[0], q[1]
```

- **They are written as the gates they come to**, without loops or gate definitions, so parameters need values
  first. The circuit that `compose` is called on is the exception: its program stays as it is, parameters too.
- **The phase of the whole state is kept**, since it is one between qubits once the circuit is controlled.
- **A circuit that measures, resets, sets a bit or has an `if` or a `switch` on a bit** has no inverse and is not
  controlled. It is composed, and repeated.
- **An `if` on a bit reads what is in it by then**: a circuit that reads a bit before it measures into it reads
  what the circuit before it left there.
- **`compose` refuses a circuit that defines a gate of `stdgates.inc` itself**: the gates added to it would become
  that one.
- **A circuit with `cal` or `defcal`** is refused, since its pulses would be lost. `compose` adds to one, and its
  gates are then played as its program says.
- **`power` gives 1,000,000 instructions at most**, and what `power` and `control` give is on 4,000,000 qubits at
  most, added up over the instructions.

Nothing is added to a circuit whose program has an `end`, by `compose` or by another method: it would not be
done.

## Size

Each is of what the program comes to: a loop counts every pass, and a gate the program defines counts as the
gates in it. So each returns an error where the program is not [evaluated](evaluation.md).

| | |
|---|---|
| `depth()` | How many steps the circuit takes if operations on different qubits are done at once. A barrier is no step |
| `size()` | How many gates, measurements, resets and delays it has |
| `count_ops()` | How many of each operation it has, by name: `{"cx": 1, "h": 1, "measure": 2}`. An `if` on what is measured is one, `if_else`, and a gate with open controls has [a name of its own](./evaluation.md#modifiers) |

## Parameters

The inputs of a circuit's program are its parameters, as a `Parameter` is in Qiskit.

```rust
let circuit = QuantumCircuit::from_qasm("input float theta; qubit q; rx(theta) q;")?;
let names = circuit.parameters();                         // ["theta"]
let bound = circuit.assign_parameters(&[("theta", 0.5)])?;
```

A gate is added with them by `append_expressions`, whose angles are written as OpenQASM 3 writes them:

```rust
let mut circuit = QuantumCircuit::new(1, 0)?;
circuit.append_expressions("rx", &["theta"], &[0])?;
circuit.append_expressions("rz", &["2 * theta + pi / 2"], &[0])?;
```

- **A name the program does not have is a new parameter**: `input float theta;` is added at the start of the program.
- **`1/2` is 0**, as it is in OpenQASM 3, which divides whole numbers to a whole number: write `0.5`, or `theta / 2`.

| | |
|---|---|
| `append_expressions(name, params, qubits)` | Applies a gate by its name, with angles of numbers, names, operators and functions such as `sin` |
| `parameters()` | The names of the parameters still without a value |
| `assign_parameters(values)` | A new circuit with these parameters given values. The others stay parameters |

A circuit is evaluated, simulated and drawn once every parameter has a value.

An input that is an array or a `complex` is several parameters, `a[0]` and `a[1]`, or `real(z)` and `imag(z)`, which
are given their values together. An input may be a size: `input int n; qubit[n] q;` is a circuit with no qubits and
no bits until `n` is given. Nothing is added to it before that.

## Refused

A method that cannot add what it is asked returns an `InvalidInput` error and leaves the circuit as it was: a
qubit the circuit does not have, a gate on one qubit twice, a gate of `stdgates.inc` given the wrong number of
angles or qubits, an angle that is not a finite number, or a register whose name is taken.

A gate the program defines is checked when the program is [evaluated](evaluation.md).
