# Observables

An observable is what is asked of a circuit besides its counts: its energy, the parity of two qubits, how far
a qubit leans towards 1. It is written as a sum of Pauli strings, and what it is expected to measure is its
mean over many shots.

```rust
use qrace_sdk::{QuantumCircuit, SparsePauliOp, get_statevector};

let mut circuit = QuantumCircuit::new(2, 0)?;
circuit.h(0)?;
circuit.cx(0, 1)?;

let operator = SparsePauliOp::from_list(&[("ZZ", 1.0), ("XX", 0.5)])?;
let value = get_statevector(&circuit)?.expectation_value(&operator)?;
// 1.5: the qubits of a Bell pair agree in Z and in X
```

## Pauli operators

`SparsePauliOp::from_list` takes Pauli strings, each with the number it is multiplied by, as Qiskit's does.

- **A string has a letter a qubit**: `I`, `X`, `Y` or `Z`.
- **Qubit 0 is the last letter**, as it is the last character of a count's key: `IZ` is a Z on qubit 0.
- **The strings of an operator are as long as one another**, and of 10,000 letters at most.
- **A number is real.** Qiskit's may be complex, which what is measured never is.

| | |
|---|---|
| `num_qubits()` | How many qubits the operator is on |
| `to_list()` | The strings with their numbers, as `from_list` takes them |

## From a state

`get_statevector` gives the state a circuit leaves as a `Statevector`. It is exact: no shots, and no noise.

| | |
|---|---|
| `num_qubits()` | How many qubits the state is of |
| `amplitudes()` | The amplitude of each value of the qubits, at the index whose bit `q` is the value of qubit `q` |
| `into_amplitudes()` | The same, with nothing copied |
| `probabilities()` | How likely each value is to be measured, at the same index |
| `probabilities_dict()` | The same by the value as a count's key writes it, without the values that are never measured |
| `expectation_value(operator)` | What the state is expected to measure of an operator |
| `evolve(circuit)` | The state that a circuit on as many qubits leaves of this one |
| `sample_counts(shots, seed)` | The counts of measuring every qubit of that many copies of the state |
| `measure(qubits, seed)` | What some qubits are measured as, or every one if none is named, and the state after that |

The state is for a circuit that neither measures nor resets a qubit it has used, of 28 qubits at most. No call changes a
state: `evolve` and `measure` give one of their own. A circuit that evolves a state resets no qubit at all. The same
seed gives the same counts and the same value, which is written as a key of counts is, the first of the measured qubits
last.

In Rust, `evolve` takes a program, and `evolve_statevector(&state, &circuit)` a circuit.

### From a label

`Statevector::from_label("+0")` makes a state with a letter a qubit, qubit 0 last, as Qiskit does:

| Letter | The qubit is |
|---|---|
| `0`, `1` | 0, or 1 |
| `+`, `-` | What an `h` makes of a 0, or of a 1 |
| `r`, `l` | What an `h` and then an `s` make of a 0, or of a 1 |

## From a circuit

`get_expectation_value` gives what an operator is expected to measure of the state a circuit leaves, with no state asked
for. So it is also for a [Clifford circuit](./simulator.md#clifford-circuits-on-many-qubits) of more than 28 qubits, up
to 10,000, whose state no memory holds:

```rust
use qrace_sdk::{QuantumCircuit, SparsePauliOp, get_expectation_value};

let mut circuit = QuantumCircuit::new(500, 0)?;
circuit.h(0)?;
for qubit in 0..499 {
    circuit.cx(qubit, qubit + 1)?;
}

let parity = SparsePauliOp::from_list(&[(&"X".repeat(500), 1.0)])?;
assert_eq!(get_expectation_value(&circuit, &parity)?, 1.0);
```

- **It is exact**, as from a state: no shots, and no noise, which [an estimate](#on-noisy-qubits) has.
- **The circuit measures nothing**, not even at its end, and resets no qubit it has used: it would leave no one state.
  Such a circuit is refused; the mean of its shots is [an estimate](#on-noisy-qubits), or that
  [from counts](#from-counts).
- **The operator is on every qubit of the circuit**, those it does not use among them.
- **It is fast**: the parities of all 499 neighbours in this circuit take 10 milliseconds, its gates among them.

## On noisy qubits

`estimate_expectation_value` gives the mean of an operator, with any letters, over the shots of a simulation with
[noise](./simulator.md#noise), and of a circuit that measures as it goes.

```rust
use qrace_sdk::{
    NoiseModel, QuantumCircuit, SimulationOptions, SparsePauliOp, estimate_expectation_value,
};

let mut circuit = QuantumCircuit::new(1, 0);
circuit.h(0)?;

let noise = NoiseModel { phase_flip: 0.1, ..NoiseModel::default() };
let options = SimulationOptions { shots: 10_000, noise, ..SimulationOptions::default() };
let x = SparsePauliOp::from_list(&[("X", 1.0)])?;
let value = estimate_expectation_value(&circuit, &x, &options)?;
assert!((value - 0.8).abs() < 0.05); // 1 without the noise
```

- **It is an estimate**: the mean, over the shots, of what each one's state is expected to measure. Four times the
  shots halve what it is off by. A circuit that measures nothing, without noise, has it exactly.
- **No gate turns a qubit for its X or Y**, so there is no error of such a gate in it. A wrong reading is in it, for
  each letter that is not `I`.
- **The circuit may measure, reset and have an `if` or a `while`**: the operator is then on the state after them. Leave
  out a measurement at the end, after which nothing is left of an X or a Y.

## From counts

`get_expectation_value_of_counts` gives the mean of an operator over the shots a simulation counted, noise
and all, or over counts from a device.

```rust
use qrace_sdk::{SimulationOptions, SparsePauliOp, get_expectation_value_of_counts, simulate};

circuit.measure_all()?;
let result = simulate(&circuit, &SimulationOptions::default())?;
let parity = SparsePauliOp::from_list(&[("ZZ", 1.0)])?;
let value = get_expectation_value_of_counts(&result.counts, &parity)?;
```

- **The operator is of `I` and `Z` only.** A count says what each qubit was, and nothing of its phase. For an
  X, put an `h` on the qubit before it is measured, and ask for a Z; for a Y, an `sdg` and then an `h`. A simulation
  needs neither: see [an estimate](#on-noisy-qubits).
- **A bit stands for the qubit of its place**: the last character of a key is the last letter of a string. So
  measure qubit `i` into bit `i`, as `measure_all` does.
- **A key has as many bits as the operator has qubits**, the spaces between registers aside.

## Gradients

`get_gradient` gives how fast the value of an operator grows with each parameter of a circuit, for an optimizer that
goes downhill, as VQE's does.

```rust
use qrace_sdk::{Entanglement, SparsePauliOp, get_gradient, get_statevector, real_amplitudes};

let energy = SparsePauliOp::from_list(&[("ZZ", 1.0), ("XI", 0.5), ("IX", 0.5)])?;
let ansatz = real_amplitudes(2, Entanglement::Linear, 1)?;
let names = ansatz.parameters();
let mut angles = vec![0.1; names.len()];
for _ in 0..200 {
    let values: Vec<(&str, f64)> = names.iter().map(String::as_str).zip(angles.clone()).collect();
    let gradient = get_gradient(&ansatz, &values, &energy)?;
    for (angle, slope) in angles.iter_mut().zip(&gradient) {
        *angle -= 0.2 * slope;
    }
}

let values: Vec<(&str, f64)> = names.iter().map(String::as_str).zip(angles).collect();
let state = get_statevector(&ansatz.assign_parameters(&values)?)?;
assert!((state.expectation_value(&energy)? + 2.0_f64.sqrt()).abs() < 1e-3); // the least there is
```

- **A number a parameter**, in the order of `circuit.parameters()`. Every parameter is given a value.
- **It is not a rough slope between two expected values.** It follows from the state at each gate, to about nine digits
  where an angle grows evenly with its parameter, as `2 * a` does, and to about five where it bends, as `sin(100 * a)`
  does.
- **An angle may be any expression of parameters**: `rx(2 * a)`, `ctrl @ U(a, a, 0)`, `rz(sin(a * b))`, and one
  parameter in many gates.
- **An angle with a size grows from the step it is at**: an `angle[20]` goes from step to step, and between two of them
  nothing would grow. A program that compares such an angle of a parameter with its step has no gradient.
- **The circuit is run once forward and once back**, on two states, however many parameters it has. 40 parameters on 20
  qubits take a quarter of a second.
- **The program is worked out four times more for each parameter**, so a thousand parameters in a thousand gates take
  seconds even on one qubit.

These have no gradient, and are `InvalidInput`:

- A gate that jumps at the value of the parameter, or closer to it than a millionth: after an `if` on it, say. A jump of
  an angle too small to change the slope by a hundredth is not noticed.
- A parameter that is a whole number, or a power that is one: `pow(a) @ x q` is one gate for `a` at 1.9, and two at 2.
- An angle that grows about 10⁹ times as fast as its parameter, or less for a parameter far from 0: about 10³ times
  for one at a million. Give a time in microseconds and not in seconds. Past 10¹² times, a slope may be wrong and not
  refused.
- A parameter above 1,000,000, or below -1,000,000.

## Refused

Each as `InvalidInput`: an operator with no strings, with strings of different lengths, or with a letter that
is no Pauli; a state or a key that is not of the operator's qubits; counts of no shots; and an X or a Y asked
of counts.
