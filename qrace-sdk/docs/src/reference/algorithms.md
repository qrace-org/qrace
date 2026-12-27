# Ready-made circuits

The parts that quantum algorithms are put together from, each a function that gives a `QuantumCircuit`. What it
gives is a circuit as any other: `compose` puts it into yours, and `inverse`, `control` and `power` change it.

| Function | Gives |
|---|---|
| `qft(num_qubits)` | The quantum Fourier transform |
| `phase_estimation(num_evaluation_qubits, unitary)` | How far a circuit turns the phase of a state |
| `grover_oracle(marked_states)` | What marks the values a search looks for |
| `grover_operator(oracle, state_preparation)` | One step of Grover's search |
| `real_amplitudes(num_qubits, entanglement, reps)`, `efficient_su2(…)` | An ansatz for VQE |
| `qaoa_ansatz(cost_operator, reps)` | The ansatz of QAOA |
| `prepare_state(amplitudes)` | A given state, made of qubits at 0 |
| `adder(num_state_qubits)`, `multiplier(num_state_qubits)` | The sum and the product of two numbers |

Numbers are read as everywhere in alqontrol: qubit 0 is the lowest bit.

A circuit that is given to one of these, as an oracle or a `unitary`, is of gates only. One that measures, resets,
sets a bit or has an `if` on one is `InvalidInput`. `phase_estimation` and `grover_operator` refuse one with
[parameters](circuit.md#parameters) too: give them values first.

## The Fourier transform

`qft(n)` turns the amplitudes of a state into their Fourier transform. The amplitude of the number `y` becomes the
sum, over all numbers `x`, of `e^(2πi·x·y/2ⁿ) / √2ⁿ` times the amplitude of `x`.

```rust
use alqontrol::{DrawOptions, draw, qft};

print!("{}", draw(&qft(3)?, &DrawOptions::default())?);
```

```text
                                             ┌───┐
q_0: ────────────────────■──────────────■────┤ H ├─X─
                         │    ┌───┐┌────┴───┐└───┘ │
q_1: ──────────■─────────┼────┤ H ├┤ P(π/2) ├──────┼─
     ┌───┐┌────┴───┐┌────┴───┐└───┘└────────┘      │
q_2: ┤ H ├┤ P(π/2) ├┤ P(π/4) ├─────────────────────X─
     └───┘└────────┘└────────┘
```

It has a gate for each pair of qubits, and is `Unsupported` for more than 1,024 qubits.

## Phase estimation

Some states are changed by a circuit in their phase alone: `p(θ)` turns a qubit that is 1 by `θ`, and leaves it 1.
`phase_estimation` measures how far.

```rust
use std::f64::consts::TAU;

use alqontrol::{QuantumCircuit, SimulationOptions, phase_estimation, simulate};

// A turn of 3/8 of a circle.
let mut turn = QuantumCircuit::new(1, 0)?;
turn.p(TAU * 3.0 / 8.0, 0)?;

// Three qubits to read the phase from, then the qubit that is turned, which has to be 1.
let mut circuit = QuantumCircuit::new(4, 3)?;
circuit.x(3)?;
let mut circuit = circuit.compose(&phase_estimation(3, &turn)?, &[], &[])?;
for qubit in 0..3 {
    circuit.measure(qubit, qubit)?;
}

let counts = simulate(&circuit, &SimulationOptions::default())?.counts;
assert_eq!(counts["011"], 1024); // 3, so 3/8 of a turn
```

With `n` evaluation qubits the answer is a number of `2ⁿ`ths of a turn. A phase between two of them gives most
often one of the two. Each evaluation qubit more makes the answer twice as fine and the circuit twice as long,
as `unitary` is done `2ⁿ - 1` times in all. More than 30 evaluation qubits are `InvalidInput`, and a circuit with
more than 900,000 gates of `unitary` is `Unsupported`.

The circuit has two registers: `evaluation`, whose qubits come first, and `q`, the qubits of `unitary`.

## Grover's search

A search finds the values that an oracle marks, in about the square root of the steps that trying them one by one
takes. An oracle is any circuit that turns the sign of the amplitude of the values looked for. `grover_oracle`
makes one of the values themselves, for trying the search out: one for a real problem works them out.

```rust
use alqontrol::{
    QuantumCircuit, SimulationOptions, grover_operator, grover_oracle, optimal_num_iterations, simulate,
};

let step = grover_operator(&grover_oracle(&["10110"])?, None)?;
let num_steps = optimal_num_iterations(1, 5)?; // 1 value marked, of the 32 of 5 qubits

let mut circuit = QuantumCircuit::new(5, 0)?;
for qubit in 0..5 {
    circuit.h(qubit)?;
}
let mut circuit = circuit.compose(&step.power(num_steps as i32)?, &[], &[])?;
circuit.measure_all()?;

let counts = simulate(&circuit, &SimulationOptions::default())?.counts;
assert!(counts["10110"] > 950); // of 1,024
```

- **A value is written as a key of counts is**, qubit 0 last.
- **The search starts from every value alike**, an `h` on each qubit. A search that starts elsewhere gives
  `grover_operator` the circuit that prepares its start, `Some(&start)`, and begins with it.
- **More steps are not better.** Each turns the state on by the same angle, past the marked values if it is done too
  often. `optimal_num_iterations(num_solutions, num_qubits)` is the number that comes nearest, for up to 52 qubits.
- **An oracle marks up to 400,000 digits**: 20,000 values of 20 qubits, say. More are `Unsupported`.
- **The step has the sign of the textbook**, so `phase_estimation` of it counts how many values are marked.

## Ansatzes: VQE and QAOA

VQE and QAOA vary the angles of a circuit until an operator is expected to measure the least. The circuit is an
ansatz, and its angles are [parameters](circuit.md#parameters): `assign_parameters` gives them values.

```rust
use std::f64::consts::PI;

use alqontrol::{SparsePauliOp, get_statevector, qaoa_ansatz};

// Four nodes in a ring, cut in two so that the most edges are between the halves: each edge
// that is cut gives -1, and each that is not gives 1.
let cost = SparsePauliOp::from_list(&[("IIZZ", 1.0), ("IZZI", 1.0), ("ZZII", 1.0), ("ZIIZ", 1.0)])?;

let ansatz = qaoa_ansatz(&cost, 1)?;
assert_eq!(ansatz.parameters(), ["beta_0", "gamma_0"]);

let circuit = ansatz.assign_parameters(&[("beta_0", 3.0 * PI / 8.0), ("gamma_0", PI / 8.0)])?;
let expected = get_statevector(&circuit)?.expectation_value(&cost)?;
assert!((expected + 2.0).abs() < 1e-9); // 3 of the 4 edges are cut on average
```

| Ansatz | Gates | Parameters |
|---|---|---|
| `real_amplitudes` | A layer of `ry`, and then `reps` times a layer of `cx` and one of `ry` | `theta_0` and on, `reps + 1` a qubit |
| `efficient_su2` | The same, with an `rz` after each `ry` | `theta_0` and on, `2 * (reps + 1)` a qubit |
| `qaoa_ansatz` | An `h` on each qubit, and then `reps` times `e^(-i·gamma·C)` and `rx(2·beta)` on each | `beta_0` and on, then `gamma_0` and on, `reps` of each |

`entanglement` says which qubits a layer of `cx` ties:

| | |
|---|---|
| `Entanglement::ReverseLinear` | Each qubit with the next, the last pair first. It gives what `Full` gives, with fewer gates, and is the default |
| `Entanglement::Linear` | Each qubit with the next, the first pair first |
| `Entanglement::Circular` | The last qubit with the first, and then as `Linear` |
| `Entanglement::Full` | Each qubit with every one after it |

A cost whose Pauli strings do not commute is done string by string, in their order. An ansatz of more than
100,000 gates is `Unsupported`.

## Preparing a state

`prepare_state` gives the circuit that makes a state of qubits at 0. It is given the amplitude of each value, in the
order `Statevector::amplitudes` has them.

```rust
use alqontrol::{Complex64, get_statevector, prepare_state};

let half = Complex64::from(0.5);
let state = [half, half * Complex64::I, Complex64::ZERO, Complex64::from(0.5_f64.sqrt())];

let circuit = prepare_state(&state)?;

let amplitudes = get_statevector(&circuit)?.into_amplitudes();
assert!((amplitudes[1] - state[1]).norm() < 1e-9);
```

The squares of the sizes have to add up to 1, or the state is `InvalidInput`. The gates double with each qubit, to
about `6 * 2^n`: a state of more than 16 qubits is `Unsupported`. A state with a pattern, such as every value alike,
takes far fewer gates written by hand.

## Sums and products

`adder` makes `b` of two registers the sum `a + b`, and `multiplier` writes `a * b` into a register of its own. Both
do so for every value the registers have at once.

```rust
use alqontrol::{QuantumCircuit, SimulationOptions, adder, simulate};

// a = 3 on qubits 0 and 1, and b = 2 on qubits 2 and 3.
let mut circuit = QuantumCircuit::new(6, 0)?;
circuit.x(0)?;
circuit.x(1)?;
circuit.x(3)?;
let mut circuit = circuit.compose(&adder(2)?, &[], &[])?;
circuit.measure_all()?;

let counts = simulate(&circuit, &SimulationOptions::default())?.counts;
assert_eq!(counts["010111"], 1024); // helper 0, carry 1, b 01 and a 11: 3 + 2 = 0b101
```

| Function | Registers, in order | |
|---|---|---|
| `adder(n)` | `a` and `b`, `n` qubits each, `carry` and `helper`, one each | `carry` is flipped where the sum needs one bit more. The `inverse` subtracts |
| `multiplier(n)` | `a` and `b`, `n` qubits each, `product`, `2n`, and `helper`, one | `product` has to be 0 before |

`helper` has to be 0 before, and is 0 again after. An adder has at most 10,000 qubits a number and a multiplier 128,
and more is `Unsupported`.
