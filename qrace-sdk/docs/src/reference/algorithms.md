# Ready-made circuits

The parts that quantum algorithms are put together from, each a function that gives a `QuantumCircuit`. What it
gives is a circuit as any other: `compose` puts it into yours, and `inverse`, `control` and `power` change it.

| Function | Gives |
|---|---|
| `qft(num_qubits)` | The quantum Fourier transform |
| `phase_estimation(num_evaluation_qubits, unitary)` | How far a circuit turns the phase of a state |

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
