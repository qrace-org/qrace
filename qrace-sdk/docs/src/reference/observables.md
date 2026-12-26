# Observables

An observable is what is asked of a circuit besides its counts: its energy, the parity of two qubits, how far
a qubit leans towards 1. It is written as a sum of Pauli strings, and what it is expected to measure is its
mean over many shots.

```rust
use alqontrol::{QuantumCircuit, SparsePauliOp, get_statevector};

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
- **The strings of an operator are as long as one another**, and of 64 letters at most.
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

The state is for a circuit that neither measures nor resets a qubit it has used, of 28 qubits at most.

## From counts

`get_expectation_value_of_counts` gives the mean of an operator over the shots a simulation counted, noise
and all, or over counts from a device.

```rust
use alqontrol::{SimulationOptions, SparsePauliOp, get_expectation_value_of_counts, simulate};

circuit.measure_all()?;
let result = simulate(&circuit, &SimulationOptions::default())?;
let parity = SparsePauliOp::from_list(&[("ZZ", 1.0)])?;
let value = get_expectation_value_of_counts(&result.counts, &parity)?;
```

- **The operator is of `I` and `Z` only.** A count says what each qubit was, and nothing of its phase. For an
  X, put an `h` on the qubit before it is measured, and ask for a Z; for a Y, an `sdg` and then an `h`.
- **A bit stands for the qubit of its place**: the last character of a key is the last letter of a string. So
  measure qubit `i` into bit `i`, as `measure_all` does.
- **A key has as many bits as the operator has qubits**, the spaces between registers aside.

## Refused

Each as `InvalidInput`: an operator with no strings, with strings of different lengths, or with a letter that
is no Pauli; a state or a key that is not of the operator's qubits; counts of no shots; and an X or a Y asked
of counts.
