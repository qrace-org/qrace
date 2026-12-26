# Simulating

`simulate` runs a circuit a number of times, each a shot, and counts what its bits measured. Gates are exact:
each is its matrix. [Noise](#noise) is asked for.

```rust
use alqontrol::{QuantumCircuit, SimulationOptions, simulate};

let mut circuit = QuantumCircuit::new(2, 2)?;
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
| `noise` | none | What goes wrong with the qubits: a [`NoiseModel`](#noise) |

Without a seed, each run has a seed of its own. The result names it in `seed`, so a run can be had again.

## Counts

`counts` has, for each value the bits had at the end of a shot, how many shots gave it. A bit has what was
last measured into it, or what the program last gave it. A key is written as Qiskit
writes it:

- A character a bit, the first bit last, as in a binary number. A circuit that flips qubit 0 of two and
  measures both counts `01`.
- A space between registers, the first register last.
- A bit nothing is measured into is `0`.

### Counts of a run on hardware

A circuit that ran through rfqontrol comes back bit by bit: under `c[0]`, a 0 or a 1 for every shot.
`get_counts_of_shots` counts them under the same keys as a simulation, so the two are compared as they are:

```rust
use rfqontrol::qblox::AcquisitionValues;

let mut measured = BTreeMap::new();
for (bit, result) in cluster.get_results(&instructions)? {
    if let AcquisitionValues::Thresholded(values) = result.values {
        measured.insert(bit, values);
    }
}
let counts = alqontrol::get_counts_of_shots(&circuit, &measured)?;
```

A bit that is measured into twice has two values a shot, and the last one counts. A shot in which nothing was
acquired for a bit is refused.

## The state

`get_statevector` gives the state a circuit leaves as a [`Statevector`](observables.md#from-a-state): an
amplitude for each value of its qubits, at the index whose bit `q` is the value of qubit `q`. It is for a
circuit that neither measures nor resets a qubit it has used: one that does leaves a different state from shot
to shot. It
is given for 28 qubits at most, and with exact gates.

## Noise

A `NoiseModel` says what goes wrong with a qubit, and how often. Each shot is one way things went: an error
happens in it or does not, by chance, so many shots count as noisy qubits would.

```rust
use alqontrol::{NoiseModel, Relaxation, SimulationOptions};

let noise = NoiseModel {
    depolarizing: 0.001,
    depolarizing_two_qubit: 0.01,
    readout_0_as_1: 0.02,
    readout_1_as_0: 0.03,
    relaxation: Some(Relaxation { t1: 50e-6, t2: 70e-6, gate_seconds: 20e-9 }),
    ..NoiseModel::default()
};
let options = SimulationOptions { noise, ..SimulationOptions::default() };
```

| Field | |
|---|---|
| `bit_flip` | The chance that a gate flips a qubit it is on: an X after it |
| `phase_flip` | The chance that a gate flips the phase of a qubit it is on: a Z after it |
| `depolarizing` | The chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely |
| `depolarizing_two_qubit` | The same chance for a gate on two qubits or more, for each of its qubits |
| `relaxation` | T1 and T2 in seconds, and how long a gate lasts |
| `readout_0_as_1` | The chance that a qubit at 0 is read as 1 |
| `readout_1_as_0` | The chance that a qubit at 1 is read as 0 |

- **A chance is from 0 to 1**, and each is 0 unless set.
- **An error after a gate is on each of its qubits apart**, its controls with them. A gate on two qubits has
  no error that is on both at once.
- **A qubit relaxes while it waits**: during a `delay`, for as long as the delay lasts, and after each gate it
  is in, for `gate_seconds`. One at 1 falls to 0 as T1 says, and the phase between 0 and 1 fades as T2 says.
  T2 is at most twice T1, which is what falling alone makes it.
- **A wrong reading changes the bit and not the qubit.** A program that acts on the bit acts on what was read.
- **A barrier, a reset and `gphase` have no error.**

`depolarizing` is not Qiskit Aer's number of that name. Aer's error leaves the qubit as it was a quarter of
the times it strikes, so the same noise is three quarters of Aer's number here.

## How shots are run

With noise, every shot is played from its start. Without it:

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

A simulation without noise draws no number for it: a seed counts the same whether the library has noise or
not. A `delay` changes nothing unless the noise has a `relaxation`.

## Refused

- A circuit with no bits: there is nothing to count. `measure_all` measures every qubit into new bits.
- No shots.
- Noise with a chance that is not from 0 to 1, a T1 or T2 that is no time above 0, or a T2 above twice T1.
- What the [evaluation](evaluation.md) of the program refuses.
