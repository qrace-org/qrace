# Circuits

A `QuantumCircuit` is an OpenQASM 3 program and the methods that add to it. The names and the order of
arguments are Qiskit's.

```rust
use alqontrol_circuit::QuantumCircuit;

let mut circuit = QuantumCircuit::new(2, 2);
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
| `QuantumCircuit::new(num_qubits, num_clbits)` | Qubits in a register `q` and bits in a register `c` |
| `QuantumCircuit::from_qasm(text)` | The circuit a program is |
| `QuantumCircuit::from_program(tree)` | The circuit a syntax tree of rfqontrol's parser is |
| `add_quantum_register(size, name)`, `add_classical_register(size, name)` | More qubits or bits, numbered after those there are |

A program that is read is kept whole: its loops, its gate definitions, its `cal` and `defcal` blocks. What is
added goes at its end, and `to_qasm` writes all of it. Comments are not kept, as the syntax tree has none.

A program in a file is read with `QuantumCircuit::from_qasm_file(path)`. A file it includes, other than
`stdgates.inc`, is read from beside it, and its statements take the place of the `include`: the circuit then
holds all of the program, and `to_qasm` writes it as one file. A mistake in an included file is told at the
`include`, with the file's name and the line in it.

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

## Parameters

The inputs of a circuit's program are its parameters, as a `Parameter` is in Qiskit.

```rust
let circuit = QuantumCircuit::from_qasm("input float theta; qubit q; rx(theta) q;")?;
let names = circuit.parameters();                         // ["theta"]
let bound = circuit.assign_parameters(&[("theta", 0.5)])?;
```

| | |
|---|---|
| `parameters()` | The names of the parameters still without a value |
| `assign_parameters(values)` | A new circuit with these parameters given values. The others stay parameters |

A circuit is evaluated, simulated and drawn once every parameter has a value.

## Refused

A method that cannot add what it is asked returns an `InvalidInput` error and leaves the circuit as it was: a
qubit the circuit does not have, a gate on one qubit twice, a gate of `stdgates.inc` given the wrong number of
angles or qubits, an angle that is not a finite number, or a register whose name is taken.

A gate the program defines is checked when the program is [evaluated](evaluation.md).
