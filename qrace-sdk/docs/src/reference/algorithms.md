# Ready-made circuits

The parts that quantum algorithms are put together from, each a function that gives a `QuantumCircuit`. What it
gives is a circuit as any other: `compose` puts it into yours, and `inverse`, `control` and `power` change it.

| Function | Gives |
|---|---|
| `qft(num_qubits)` | The quantum Fourier transform |
| `phase_estimation(num_evaluation_qubits, unitary)` | How far a circuit turns the phase of a state |
| `grover_oracle(marked_states)` | What marks the values a search looks for |
| `grover_operator(oracle, state_preparation)` | One step of Grover's search |

Numbers are read as everywhere in alqontrol: qubit 0 is the lowest bit.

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
as `unitary` is done `2ⁿ - 1` times in all.

The circuit has two registers: `evaluation`, whose qubits come first, and `q`, the qubits of `unitary`. A
`unitary` that measures, resets or branches is `InvalidInput`.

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
  often. `optimal_num_iterations(num_solutions, num_qubits)` is the number that comes nearest.
- **The step has the sign of the textbook**, so `phase_estimation` of it counts how many values are marked.
