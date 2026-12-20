# Twin

`rfqontrol-twin` puts a chip behind an emulated Qblox cluster, for tests. A program connects to the
cluster as to a real one; what it measures is what the chip's physics gives. A calibration can then be
run against it, and what it finds checked against the values the chip was given.

It is not part of the library, and is built from the same reading of Qblox's documentation as
rfqontrol: the two can share a misreading. The chip is ported from
[tergite-twin](https://github.com/tergite/tergite-twin).

## Start one

From a shell, with a chip and its wiring:

```sh
cargo run -p rfqontrol-twin -- --chip chip.toml --wiring wiring.toml --port 5025
```

| Option | What it is |
| --- | --- |
| `--chip FILE` | The chip, in TOML, JSON or YAML by its extension. |
| `--wiring FILE` | Which output and input reaches which line of the chip. |
| `--cluster NAME` | The name the wiring gives the cluster; `cluster` if left out. |
| `--port PORT` | The local port; 0 picks a free one. 5025 if left out. |
| `--module SLOT=TYPE` | A module, as for `rfqontrol-emulator`. Each other slot the wiring names is a QRM-RF if a feedline reaches it, and a QCM-RF if not. |

It prints the address it listens on and runs until stopped. A chip or wiring that is refused, or that does
not match the cluster, ends it with exit code 2 and the reason.

In Rust, `Twin::start(chip, wiring, cluster, &config)` gives a running `ClusterEmulator` with the twin
behind it; `Twin::new` gives the twin, a `Link`, to set on one with `ClusterEmulator::set_link`.
`Chip::read` and `Wiring::read` read the files.

## The chip

```toml
# so that each run reads the same
noise_seed = 7

[transmons.q0]
frequency = 4.8e9
anharmonicity = -230e6
rabi_frequency = 25e6
t1 = 60e-6
t2 = 50e-6

[resonators.q0]
frequency = 6.5e9
dispersive_shift = -1e6
bare_frequency = 6.502e9
critical_amplitude = 0.5
internal_quality = 1e6
coupling_quality = 2e4
```

Frequencies are in Hz and times in seconds. Each transmon has a resonator of its name. A misspelt or
missing value is refused, and so is a value out of its range.

| Value | What it is |
| --- | --- |
| `frequency` of a transmon | Of its transition from \|0⟩ to \|1⟩. |
| `anharmonicity` | Of \|1⟩ to \|2⟩ less that of \|0⟩ to \|1⟩; negative for a transmon. |
| `rabi_frequency` | Of a resonant drive of amplitude 1 at the chip: a square pulse of amplitude a and duration d turns the transmon by 2 × `rabi_frequency` × a × d half turns. |
| `t1`, `t2` | Its relaxation and dephasing times; `t2` is at most twice `t1`. |
| `phase_direction` | `"ahead"` or `"behind"`, the default: which way a phase shift of the NCO turns the carrier at the transmon. See [below](#the-direction-of-a-phase). |
| `frequency` of a resonator | Of its dip with its transmon in \|0⟩, at a weak readout. |
| `dispersive_shift` | How far the dip moves with the transmon in \|1⟩; twice that in \|2⟩. |
| `bare_frequency`, `critical_amplitude` | Where the dip goes at a strong readout, and the amplitude at the chip that takes it half way. |
| `internal_quality`, `coupling_quality` | Its quality factors. |
| `noise_seed` | Decides which level each reading finds and the noise on it. Without one, each twin draws differently. |

## The wiring

```toml
[drives.q0]
component = "cluster"
slot = 2
index = 0

[[feedlines]]
transmons = ["q0"]
source = { component = "cluster", slot = 4, index = 0, gain = -20 }
sink = { component = "cluster", slot = 4, index = 0 }
delay = 100
noise = 1e-3
```

A connector is an RF output or input of a module: `component` is the cluster's name, `slot` the module's,
`index` the output or input, and `gain` the cable's in dB, 0 if left out. A drive takes an output to a
transmon's drive line. A feedline takes an output past its transmons' resonators to an input, `delay`
nanoseconds later, with `noise` the standard deviation of the I, and of the Q, that the input averages
over a microsecond, before the module's attenuation.

The wiring is written apart from the hardware configuration of the compiler, which the twin never reads: a
hardware configuration that names the wrong output then drives the wrong line, as in the lab. It is checked
against the chip and the cluster: every transmon it names is on the chip, every connector is an RF output
or input of a module in its slot, a transmon hangs on one feedline at most, and an input takes one.

## A run

Each run starts the chip in its ground state.

- **A reading.** Each acquisition on a feedline's input reads its transmons, the earliest first across
  the cluster. What their drive lines carried since their last reading is played on them, and a level is
  drawn for each from its populations. A reading leaves the transmon in the mixture of its levels'
  populations, as a measurement leaves the ensemble.
- **A transmon** has three levels, in a frame that turns at its frequency. A drive turns it, at the
  amplitude that reaches the chip, by the Lindblad equation with its relaxation and dephasing; so does
  the time between drives. Nothing resets it: too short a wait between shots leaves it excited.
- **A feedline** gives back what its source sent, `delay` later, times each of its resonators'
  transmission at the level drawn, plus its noise. A resonator's transmission is a hanger's: a dip at its
  frequency, moved by `dispersive_shift` for each level of its transmon and pulled towards its bare
  frequency by a strong tone.

### The direction of a phase

A phase set on the NCO, by `set_ph`, `set_ph_delta` or the sequencer's phase offset, turns the carrier at
the transmon ahead, as Qblox documents, with `phase_direction = "ahead"`, and behind with `"behind"`, which
is what the `Rz` of qblox-scheduler needs. A chip may show either, by which side of its frequency the local
oscillator sits. A phase the NCO accumulates by its frequency turns it the same way under both.

### What it does not do yet

- Couplers, flux lines and the SPI rack: [prototype 25](../ROADMAP.md#prototype-25-couplers).
- Shots that repeat are each played: a run of many shots takes as long to play as its shots.
- Two tones that overlap on one drive line are played one after the other, from where the first ends.
- An input that counts triggers on a feedline's input reads its transmons as an acquisition does.

## How it is checked

- `tests/reference/twin_chip.py` writes what tergite-twin's chip gives for a resonator's transmission and
  for a transmon's populations after drives and waits; the twin gives the same, to 1e-9.
- Resonator spectroscopy, qubit spectroscopy, a Rabi oscillation, a Ramsey fringe on a detuned frame, a
  phase shift under each `phase_direction`, and a T1 decay are OpenQASM 3 programs that rfqontrol compiles
  and runs on the twin; each finds the value the chip was given. They are in
  `crates/rfqontrol-twin/tests/measurements.rs`, with the chip, wiring and configurations they use.
