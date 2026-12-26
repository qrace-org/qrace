# Simulating

`simulate` runs a circuit a number of times, each a shot, and counts what its bits measured. Gates are exact:
each is its matrix, and there is no noise.

```rust
use alqontrol::{QuantumCircuit, SimulationOptions, simulate};

let mut circuit = QuantumCircuit::new(2, 2);
circuit.h(0)?;
circuit.cx(0, 1)?;
circuit.measure(0, 0)?;
circuit.measure(1, 1)?;

let options = SimulationOptions { shots: 1000, seed: Some(7), ..SimulationOptions::default() };
let result = simulate(&circuit, &options)?;
// result.counts: {"00": 503, "11": 497}, or near it
```

## Options

| Field | Default | |
|---|---|---|
| `shots` | 1024 | How many times the circuit is run |
| `seed` | none | What the random numbers start from. The same seed gives the same counts |
| `max_qubits` | 28 | The most qubits a circuit may have. More than 58 are never simulated |

Without a seed, each run has a seed of its own. The result names it in `seed`, so a run can be had again.

## Counts

`counts` has, for each value the bits had at the end of a shot, how many shots gave it. A bit has what was
last measured into it, or what the program last gave it. A key is written as Qiskit
writes it:

- A character a bit, the first bit last, as in a binary number. A circuit that flips qubit 0 of two and
  measures both counts `01`.
- A space between registers, the first register last.
- A bit nothing is measured into is `0`.

## The state

`get_statevector` gives the state a circuit leaves: an amplitude for each value of its qubits, at the index
whose bit `q` is the value of qubit `q`. It is for a circuit that neither measures nor resets, since one that
does leaves a different state from shot to shot. It is given for 28 qubits at most.

## How shots are run

- **A circuit that only measures at its end is played once.** Every shot leaves the same state before the
  measurements, so the shots are drawn from that state.
- **Any other circuit is played from its start for each shot**: one with a gate on a qubit after it was
  measured, or a reset of a qubit after it was used. A measurement picks 0 or 1 as likely as the state makes
  each, and leaves the state that agrees.
- **A program whose gates depend on what it measures is run anew for each shot**, its loops and conditions
  with it, so that an `if` or a `while` on a measured bit does what the shot measured:

  ```qasm
  qubit q; bit c;
  while (!c) {
      h q;
      c = measure q;
  }
  ```

## Memory

A state has 2ⁿ amplitudes of 16 bytes for n qubits, so each qubit more doubles it:

| Qubits | Memory |
|---|---|
| 20 | 16 MiB |
| 24 | 256 MiB |
| 28 | 4 GiB |
| 30 | 16 GiB |

A circuit with more qubits than `max_qubits` is refused as `Unsupported` before anything is allocated. Every
qubit a program declares is counted, whether it is used or not.

## Random numbers

The generator is xoshiro256++, seeded with SplitMix64, and is part of the library: what a seed counts does not
change with the machine, the platform or a release of a dependency.

A `delay` changes nothing: the gates are exact, and so is a qubit that waits.

## Refused

- A circuit with no bits: there is nothing to count. `measure_all` measures every qubit into new bits.
- No shots.
- What the [evaluation](evaluation.md) of the program refuses.
