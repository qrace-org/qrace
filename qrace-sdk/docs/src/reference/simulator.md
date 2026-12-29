# Simulating

`simulate` runs a circuit a number of times, each a shot, and counts what its bits measured. Gates are exact:
each is its matrix. [Noise](#noise) is asked for.

```rust
use qrace_sdk::{QuantumCircuit, SimulationOptions, simulate};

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
| `max_qubits` | 28 | The most qubits a circuit may use, unless it is a [Clifford circuit](#clifford-circuits-on-many-qubits). At most 58 |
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

A circuit that [ran through qrace-control](../running-on-hardware.md) comes back bit by bit: under `c[0]`, a 0 or a 1
for every shot. `get_counts_of_shots` counts them under the same keys as a simulation.

- A bit that is measured into twice has two values a shot, and the last one counts.
- A shot in which nothing was acquired for a bit is refused, and so is a circuit that measures into a bit, or
  sets one, in an `if` on what it measures.
- A circuit that measures nothing has no counts: nothing says how many shots it ran.

## The state

`get_statevector` gives the state a circuit leaves as a [`Statevector`](observables.md#from-a-state): an
amplitude for each value of its qubits, at the index whose bit `q` is the value of qubit `q`. It is for a
circuit that neither measures nor resets a qubit it has used: one that does leaves a different state from shot
to shot. It is given for 28 qubits at most, and with exact gates.

## Noise

A `NoiseModel` says what goes wrong with a qubit, and how often. Each shot is one way things went: an error
happens in it or does not, by chance, so many shots count as noisy qubits would.

```rust
use qrace_sdk::{NoiseModel, Relaxation, SimulationOptions};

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
| `depolarizing_pair` | The chance that a gate on two qubits is followed by an error on the pair: an X, a Y, a Z or nothing on each, and not nothing on both, each of the 15 as likely |
| `relaxation` | T1 and T2 in seconds, and how long a gate lasts |
| `readout_0_as_1` | The chance that a qubit at 0 is read as 1 |
| `readout_1_as_0` | The chance that a qubit at 1 is read as 0 |
| `local` | The gates and qubits with [noise of their own](#noise-of-some-gates-or-qubits) |

- **A chance is from 0 to 1**, and each is 0 unless set.
- **An error after a gate is on each of its qubits apart**, its controls with them, but for `depolarizing_pair`.
- **A qubit relaxes while it waits**: during a `delay`, for as long as the delay lasts, and after each gate it
  is in, for `gate_seconds`. One at 1 falls to 0 as T1 says, and the phase between 0 and 1 fades as T2 says.
  T2 is at most twice T1, which is what falling alone makes it.
- **A wrong reading changes the bit and not the qubit.** A program that acts on the bit acts on what was read.
- **A barrier, a reset and `gphase` have no error.**

`depolarizing` is not Qiskit Aer's number of that name. Aer's error leaves the qubit as it was a quarter of
the times it strikes, so the same noise is three quarters of Aer's number here. `depolarizing_pair` is 15 sixteenths
of Aer's number for two qubits, for the same reason.

### Noise of some gates or qubits

Qubits differ, and so do gates. A `LocalNoise` names some of them, and has a `NoiseModel` for them:

```rust
use qrace_sdk::{LocalNoise, NoiseModel};

let bad_qubit = NoiseModel { depolarizing: 0.01, readout_1_as_0: 0.1, ..NoiseModel::default() };
let bad_pair = NoiseModel { depolarizing_pair: 0.05, ..NoiseModel::default() };
let noise = NoiseModel {
    depolarizing: 0.001,
    local: vec![
        LocalNoise { gate: None, qubits: vec![3], noise: bad_qubit },
        LocalNoise { gate: Some("cx".to_owned()), qubits: vec![0, 1], noise: bad_pair },
    ],
    ..NoiseModel::default()
};
```

| `qubits` | What the noise is for |
|---|---|
| None | Every qubit |
| One | That qubit, whatever gate it is in |
| Several | A gate on exactly those qubits, in any order |

- **`gate` is the name of a gate as it is played**, such as `cx` or `rz`: a gate the program defines is
  [opened](evaluation.md#what-is-done-to-get-there) before. Without one, the noise is for every gate, and for a qubit
  that waits or is read. A name that no gate of the circuit has is no error.
  With open controls it has the same name: `cx` is for `negctrl @ x` too, which `count_ops` calls `cx_o0`.
- **It is all the noise they have.** What the model says for the others is not for them, and of several that fit the
  last counts. An error on a pair is that of the gate or of the pair, and not of one of its qubits.
- **A qubit that the circuit has not** may be named: the noise of a device is for a circuit on some of it.

The tests hold the simulator to what Qiskit works out, for each of its standard gates, for random circuits of them, and
for each kind of noise.

## How shots are run

With noise, every shot is played from its start. Without it:

- **A circuit that only measures at its end is played once.** Every shot leaves the same state before the
  measurements, so the shots are drawn from that state.
- **Any other circuit is played from its start for each shot**: one with a gate on a qubit after it was
  measured, or a reset of a qubit after it was used. A measurement picks 0 or 1 as likely as the state makes
  each, and leaves the state that agrees.
- **An `if` on what is measured is one of the gates of a shot**: the side is done that the shot's bits say.
- **A program with a loop, an angle or a variable that depends on what it measures is run anew for each shot**, all it
  works out with it, so that a `while` on a measured bit does what the shot measured:

  ```qasm
  qubit q; bit c;
  while (!c) {
      h q;
      c = measure q;
  }
  ```

- **So is a long program with an `if`**: on up to 12 qubits, one of more than 10 gates a shot or 100,000 in all, as that
  is faster; on more qubits, one of more than 1,000,000 gates, as that takes less memory.

## Threads

A state of 19 qubits or more is worked on by as many threads as the machine runs at one time, or as the program is given
of it, as by a container. A gate on 22 qubits is 5 times as fast on 12 cores as on one. A swap is worked on by one.
Simulations that run at one time each take as many, so a program that runs many of large states does best a few at a
time.

A seed counts the same on any number of threads.

## Memory

A state has 2ⁿ amplitudes of 16 bytes for n qubits, so each qubit more doubles it:

| Qubits | Memory |
|---|---|
| 20 | 16 MiB |
| 24 | 256 MiB |
| 28 | 4 GiB |
| 30 | 16 GiB |

A circuit that uses more qubits than `max_qubits` is refused as `Unsupported` before anything is allocated, unless it
is a [Clifford circuit](#clifford-circuits-on-many-qubits).

- **`simulate` counts the qubits in use**: those that a gate, a measurement or a reset is on. So a circuit on five
  qubits of a device of a hundred, as `transpile` gives, takes the memory of five.
- **Every qubit is counted where the state itself is given**, by `get_statevector`, and in a program that is
  [run anew for each shot](#how-shots-are-run), whose qubits are not known before.

## Clifford circuits on many qubits

A circuit that uses more qubits than `max_qubits` runs all the same if its gates are Clifford gates: `x`, `y`, `z`,
`h`, `s`, `sdg`, `sx`, `cx`, `cy`, `cz`, `swap`, and turns by a multiple of 90 degrees such as `rx(pi / 2)`, or of 180
degrees with a control. Its state is kept as its stabilizers, the Pauli strings it agrees with, and not as amplitudes.
Error correcting codes and entangled states of hundreds of qubits are such circuits.

```rust
use qrace_sdk::{QuantumCircuit, SimulationOptions, simulate};

let mut circuit = QuantumCircuit::new(500, 0)?;
circuit.h(0)?;
for qubit in 0..499 {
    circuit.cx(qubit, qubit + 1)?;
}
circuit.measure_all()?;

let counts = simulate(&circuit, &SimulationOptions::default())?.counts;
assert_eq!(counts.len(), 2); // all 0, or all 1
```

- **Nothing has to be asked for.** A circuit that fits in amplitudes is simulated with them, and counts the same for
  a seed as it always did.
- **Measurements, resets, an `if` on a measured bit and noise work as they do otherwise**, but for a `relaxation`. A
  loop, an angle or a variable that depends on what is measured does not.
- **It is for up to 10,000 qubits.** 1,000 qubits with 30,000 gates take about a second where the circuit measures at
  its end only. One that is played shot by shot takes about as long for each shot.
  On 10,000 qubits the same gates take about 20 seconds.
- **Any other gate**, such as a `t` or a `ccx`, makes the circuit `Unsupported`.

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
