# Twin

`qrace-twin` is a digital twin of the whole setup: the Qblox clusters, the SPI racks, the
wiring and the chip. A program connects to it as to the real instruments, and what it measures is what the physics of
the chip gives. So a program can be tried without hardware, and a calibration can be checked: what it finds is compared
with the values the chip was given.

| Part of the setup | In the twin |
| --- | --- |
| Qblox clusters | They take what a real one takes, play the programs and measure, each on a local port |
| SPI racks | They keep the currents and voltages that are set, each on a local port |
| The wiring | A file that says which output and input reaches which line of the chip |
| The chip | A file with the true values of its transmons, resonators and couplers |

The instruments can also run alone, without a chip, to test what is sent to them: see
[a cluster](./qblox-cluster.md#the-emulator) and [an SPI rack](./spi-rack.md#the-emulator).

It is a crate of its own, ported from [tergite-twin](https://github.com/tergite/tergite-twin). It is built from the same
reading of Qblox's documentation as qrace-control, so the two can share a misreading.

## Start one

From a shell, with a chip and its wiring:

```sh
cargo run -p qrace-twin -- --chip chip.toml --wiring wiring.toml --port 5025
```

| Option | What it is |
| --- | --- |
| `--chip FILE` | The chip, in TOML, JSON or YAML by its extension. |
| `--wiring FILE` | Which output and input reaches which line of the chip. |
| `--cluster NAME` | The name the wiring gives the cluster; `cluster` if left out. |
| `--port PORT` | The local port; 0 picks a free one. 5025 if left out. |
| `--module-ports` | Also listen on port 25000 plus its slot for each module of the first cluster, for [the driver of `qblox-instruments`](./qblox-cluster.md#the-driver-of-qblox-instruments), and [`qblox-scheduler`](./qblox-cluster.md#qblox-scheduler) on top of it. |
| `--other-cluster NAME=PORT` | Another cluster the wiring names, and its local port; 0 picks a free one. May be repeated. |
| `--module [NAME:]SLOT=TYPE` | A module, as for `qrace-instruments-emulator`, of the cluster NAME, or of `--cluster`'s. Each other slot the wiring names is a QRM-RF if a feedline reaches it, a QCM if a flux line without a mixer does, and a QCM-RF if not. |
| `--idn TEXT` | What the cluster answers to `*IDN?`. |
| `--rack NAME=PORT` | The local port of an SPI rack the wiring names, which it must name; a free one if not given. May be repeated, once for each rack. |

Each SPI rack the wiring biases a coupler from is emulated on a TCP socket, with an S4g, or a D5a
for a bias through a resistance, at each address its biases name. A program connects to it as
`socket://127.0.0.1:PORT`, which `SpiRack::connect` takes.

It prints the addresses it listens on and runs until stopped. A chip or wiring that is refused, or that does
not match the cluster, ends it with exit code 2 and the reason.

In Rust, `Twin::start(chip, wiring, cluster, &config)` starts the twin: the cluster and the racks that the
wiring needs, and the chip. It gives their `Emulators`. `Twin::new` gives the twin, a `Link`, to
set on a cluster with `ClusterEmulator::set_link`, given each rack as an `SpiRack`: its modules and
what reads its DACs, an `Arc` of a `TcpRackEmulator` or a `RackEmulator`. `Chip::read` and
`Wiring::read` read the files. `Twin::start_clusters` and `Twin::new_with_clusters` take several
clusters, each a name and a `ClusterConfig`; `Emulators::others` holds all but the first.

### From another language

Every package starts a twin from a typed chip and a typed wiring, on free local ports, and gives the
address of its cluster and of each SPI rack, which a test connects to as to real ones. Each has
classes with the attributes of the chip and the wiring below, checked where they are made or read:
a name that is not an attribute, or a value of the wrong type, never gets as far as a twin. `seed`
replaces the chip's `noise_seed`, and `modules` gives a module by slot, as `--module` does.

```python
from qrace.control.qblox import Cluster
from qrace.twin import Chip, Twin, Wiring

chip, wiring = Chip.from_file("chip.toml"), Wiring.from_file("wiring.toml")
with Twin.start(chip, wiring, seed=7) as twin:
    with Cluster.connect(twin.cluster_address, 5.0) as cluster:
        ...
```

```go
chip, err := twin.ReadChip("chip.toml")
wiring, err := twin.ReadWiring("wiring.toml")
started, err := twin.Start(chip, wiring, twin.Options{Seed: &seed})
// ...
defer started.Stop()
addresses, err := started.Addresses()
cluster, err := qblox.Connect(ctx, addresses.Cluster, 5*time.Second)
```

In C, `qrace_twin_chip_new` and `qrace_twin_wiring_new` of `qrace-twin-ffi` make a chip and a
wiring of structs of their values, and `qrace_twin_chip_read` and `qrace_twin_wiring_read` read them
from text, each checked, into handles, which `qrace_twin_start` takes with its options in a
`QraceTwinOptions`; then `qrace_twin_get_addresses` and `qrace_twin_stop`: see
[the C ABI](./c-abi.md#the-twin). In Rust, `Twin::start_from_text`, or
`Twin::start` with a `Chip` and a `Wiring`.

## Several clusters

A wiring may put lines on modules of more than one cluster, each by its own name, and each cluster
is an emulator of its own, on its own port, with its own modules. Besides `cluster`, whose name
`--cluster` or `Options.cluster` gives, each is named to the twin: `--other-cluster` of the command,
`other_clusters` of `Twin.start` in Python (`OtherCluster`), `OtherClusters` of the `Options` in Go
and of `QraceTwinOptions` in C, and the option of that name in each other language. A line on a cluster that was not named is refused.

```toml
# The clusters daisy-chained with SYNQ cables, with one 10 MHz reference.
synq = ["drive", "readout"]

[drives.q0]
component = "drive"
slot = 2
index = 0

[[feedlines]]
transmons = ["q0"]
source = { component = "readout", slot = 4, index = 0 }
sink = { component = "readout", slot = 4, index = 0 }
```

Qblox documents two things that make clusters play together: a
[shared reference clock](https://docs.qblox.com/en/main/quickstart/installation/cluster/setup.html),
fed to the `REF in` of each, with each cluster's reference source set to external; and
[SYNQ](https://docs.qblox.com/en/main/products/architecture/cluster/synq_linq.html) cables between
them, with `sync_en` set on every participating sequencer, whose program starts with `wait_sync`. The
twin models that:

- A cluster is synchronized when `synq` names it and it was told to take its reference from its
  input: `ref: "external"` in the hardware configuration of qrace-control, or
  `Cluster.set_reference_source` with `is_internal` false. qrace-control's default is internal.
- A sequencer of a synchronized cluster that was started with `sync_en` and whose program has a
  `wait_sync` stays running, without playing, while one with `sync_en` of any of those clusters is armed
  and not yet started, as [within one cluster](./qblox-cluster.md#qblox-scheduler). They then play from one
  start. One that is stopped, or was never armed, holds no one up.
- So every cluster is armed before any is started: one started while another is not yet armed plays on
  its own. `Cluster::start` of qrace-control arms and starts one cluster, so call `arm` with each
  cluster's instructions, then `start_all_sequencers` on each.
- Every other cluster plays on its own, as soon as it is asked anything: one `synq` does not name, one on
  its own clock, or one with no started sequencer that has `sync_en` and a `wait_sync`. Its run is one of its own, which
  starts the chip in its ground state: on real instruments, such clusters start milliseconds apart, at
  an offset no one knows, by when what one of them drove has relaxed. An input of one hears nothing of
  what another plays. An offset that one holds on a flux line parks its coupler in every run.

No trigger passes between clusters: a sequencer plays on a condition of the results of its own
cluster only. An external trigger into `TRIG in` is not emulated.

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

A chip of two transmons, q0 as above and q1 like it, has a coupler between them:

```toml
[couplers.c01]
transmons = ["q0", "q1"]
max_frequency = 7e9
anharmonicity = -100e6
couplings = [80e6, 80e6]
t1 = 20e-6
t2 = 20e-6
flux_offset = 0.2
flux_per_current = 20.0
flux_per_amplitude = 0.25
```

Frequencies are in Hz and times in seconds. Each transmon has a resonator of its name, and each
coupler is between two transmons of the chip. A misspelt or
missing value is refused, and so is a value out of its range.

| Value | What it is |
| --- | --- |
| `frequency` of a transmon | Of its transition from \|0⟩ to \|1⟩. |
| `anharmonicity` | Of \|1⟩ to \|2⟩ less that of \|0⟩ to \|1⟩; negative for a transmon. |
| `rabi_frequency` | Of a resonant drive of amplitude 1 at the chip: a square pulse of amplitude a and duration d turns the transmon by 2 × `rabi_frequency` × a × d half turns. |
| `t1`, `t2` | Its relaxation and dephasing times; `t2` is at most twice `t1`. |
| `phase_direction` | `"ahead"` or `"behind"`, the default: which way a phase shift of the NCO turns the carrier at the transmon. See [below](#the-direction-of-a-phase). |
| `frequency_drift` | How far its frequency wanders, in Hz over the square root of a second, 0, the default, if it stays: as a run starts, its frequency takes a step of a random walk of that standard deviation times the square root of how long the chip played since the last step, in seconds. A seeded twin takes the same walk. Its cells are made again when it moves, so a run after a step starts without what the twin kept of the last. |
| `residual_population` | The population of \|1⟩ it relaxes to, as its bath excites it, from 0, the default, up to 0.5. Its bath then raises it at p/`t1` and lowers it at (1 - p)/`t1`, so it still relaxes in `t1`, and each level rests at p/(1 - p) of the one below: a run starts it there, and a wait between shots leaves it there. |
| `frequency` of a resonator | Of its dip with its transmon in \|0⟩, at a weak readout. |
| `dispersive_shift` | How far the dip moves with the transmon in \|1⟩; twice that in \|2⟩. |
| `bare_frequency`, `critical_amplitude` | Where the dip goes at a strong readout, and the amplitude at the chip that takes it half way. |
| `internal_quality`, `coupling_quality` | Its quality factors. |
| `noise_seed` | Decides which level each reading finds and the noise on it: twins of one seed read the same runs the same, and each run draws anew, as on a chip. Without one, each twin draws differently. |
| `flux_phase_bins` | How many bins a turn of a flux pulse's carrier phase is rounded to, from 4 to 2²⁰; exact if left out. A CZ whose phase runs on from shot to shot is then played once for each bin, as one superoperator of the cell, so a program of many CZs costs about 15 ms a shot on a first run, not 100. At 64, a CZ benchmark's populations are off by about 1e-3; at 256, by less. The phase between two drive lines of a cell whose coupler plays, which runs on from shot to shot as their frequencies differ, is rounded to as many bins, so that a stretch between readings is played once for each bin of it; a line's pulses keep their phases against each other. At 64, 20 CZs with barriers then take 12 ms a shot on a first run, not 17. A cell of more than 24 states keeps its phases. |
| `static_zz` | Whether two driven transmons are played together with the parked coupler between them, which gives them its static ZZ; `true` if left out. Turn it off for a chip of more than three transmons driven at once in a chain. |

A coupler is a transmon of a SQUID: its frequency from \|0⟩ to \|1⟩ is
`(max_frequency - anharmonicity) * (cos²(πΦ) + asymmetry² sin²(πΦ))^¼ + anharmonicity` at a flux Φ in
flux quanta.

| Value of a coupler | What it is |
| --- | --- |
| `transmons`, `couplings` | The two transmons it couples, and its exchange coupling to each, in Hz. |
| `direct_coupling` | The exchange coupling between its transmons themselves, through their capacitance, in Hz, 0 if left out. Through the coupler they couple by about `g₁g₂/Δ` with the opposite sign when it is above them, so a chip sets it to cancel their ZZ where the coupler idles; without it, their ZZ only falls as the coupler is parked farther. |
| `max_frequency`, `anharmonicity`, `asymmetry` | Its frequency at zero flux, its anharmonicity, and the asymmetry of its SQUID, 0 if left out. |
| `t1`, `t2` | Its relaxation and dephasing times, given together, or neither, for a coupler that does not decay. |
| `flux_offset` | Its flux with no current and no pulse. The values of its transmons and resonators are as it leaves them there. |
| `flux_per_current` | The flux of an ampere through its bias. |
| `flux_per_amplitude` | The flux of an amplitude of 1 at the chip on its flux line. |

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

A connector is an RF output or input of a module: `component` is the name of its cluster, `slot` the module's,
`index` the output or input, and `gain` the cable's in dB, 0 if left out. A drive takes an output to a
transmon's drive line. A feedline takes an output past its transmons' resonators to an input, `delay`
nanoseconds later, with `noise` the standard deviation of the I, and of the Q, that the input averages
over a microsecond, before the module's attenuation.

```toml
[fluxes.c01]
port = { component = "cluster", slot = 6, index = 0 }

[biases.c01]
component = "spi"
module = 1
dac = 0
```

A flux line takes an output to a coupler. On a QCM, a baseband output, the flux follows its
voltage. On a QCM-RF it takes a `mixer_frequency`, of the local oscillator of a mixer that brings the
output down: the coupler sees half the amplitude, at the difference of the frequencies. A bias takes
an output of an SPI rack to a coupler: `component` is the rack's name, `module` the module's address
and `dac` the output. On an S4g its current is the coupler's; on a D5a, given a `resistance` in ohms,
its voltage over that.

```toml
[[crosstalk]]
line = "q0"
transmon = "q1"
gain = 0.05
phase = 30
```

A crosstalk takes what a transmon's drive line plays to another transmon as well: at `gain` times the
amplitude it has at its own transmon, its carrier `phase` degrees ahead, 0 if left out. The
transmon it reaches is then played with the line's, as a driven one.

The wiring is written apart from the hardware configuration of the compiler, which the twin never reads: a
hardware configuration that names the wrong output then drives the wrong line, as in the lab. It is checked
against the chip and the instruments: every transmon and coupler it names is on the chip, every
connector is an output or input of a module in its slot, from 1 to 20, of a cluster of the twin, that
can play it, `synq` names two or more clusters of the twin, every line has
an output of its own, every bias is an output of its own of a module of its rack, at an address from 1
to 15, a transmon hangs on one feedline at most, an input takes one, and every value is a number. A
pair of transmons has one coupler, and a coupler's `transmons` and `couplings` are two each.

## A run

Each run starts the chip in its ground state, its couplers at the currents of their biases and the offsets of their flux
lines as the run is played: the cluster plays a run when it is next asked anything after the sequencers start, such
as their status, and [synchronized sequencers](#several-clusters) once all they wait for are started.

- **A reading.** Each acquisition on a feedline's input reads the transmons on it that its tones probe,
  the earliest first across the cluster. A tone probes a transmon when its resonator passes the tone
  differently, by more than 10⁻³ of the tone, in some two of its levels: a tone far from its dips
  leaves it unmeasured and played on. What their lines carried since their last reading is played on
  the transmons read and those of their cell, and one dressed state of the cell is drawn from its
  populations: the levels the reading finds. The shot is left as a projective measurement leaves it:
  the cell's density matrix is projected onto the dressed states in which the transmons read are in
  the levels found, and renormalised. The others keep their coherences, among themselves and with
  the transmons read: a transmon read later, on the same feedline or another, keeps its correlation
  with those read before, so the two qubits of a Bell pair read one after the other read alike, as
  they do read together, and a superposition of a transmon not read outlasts the reading. The
  projection is onto dressed states, of the cell's Hamiltonian, as the draw is: what it leaves does
  not move between them as the cell idles, and the chance of the levels found is what it keeps of the
  populations. A coupler is not read, but is left in its level in the state drawn: what it would
  keep of coherences is of the order of its small excitation, and would cost the stretch after the
  reading a play for each operator it adds.
- **A cell** is what is played together: a transmon alone, or transmons that a coupler joins. A
  coupler whose flux line plays in the run joins its transmons, and is a mode of their cell; a parked
  coupler between two transmons that are both driven in the run joins them too, by its static ZZ. A
  cell has at most five modes and three transmons: it keeps three excitations in all. What a run joins is known as far as the run has been played; a run of
  conditionals that joins more later plays its cells again from its start.
- **A transmon** has three levels, in a frame that turns at its frequency. A drive turns it, at the
  amplitude that reaches the chip, by the Lindblad equation with its relaxation and dephasing; so does
  the time between drives. Nothing resets it: too short a wait between shots leaves it excited. Its
  frequency and anharmonicity are its own at its couplers' flux offsets; a bias current, or the offset of a
  flux line's output, moves them.
- **A coupler** follows its flux: its offset, what the current of its bias and the offset of the output
  on its flux line add, and its flux line's signal at each moment, carrier and all. Between its
  transmons it exchanges excitations with each, so that a flux pulse at the frequency between two states of the pair, such as \|11⟩ and \|20⟩, swaps
  them: the pulse of a CZ.
- **Pulses that overlap**, on one line or on lines of one cell, and flux pulses are played together in
  steps of at most an eighth of a nanosecond, and short enough for 128 to a period of each carrier in
  the cell's frame, with the cell's loss applied each nanosecond. A drive tone alone is played exactly in
  a cell of up to ten states, and a nanosecond at a time in a larger one.
- **A feedline** gives back what its source sent, `delay` later, times each of its resonators'
  transmission at the level drawn, plus its noise. A resonator's transmission is a hanger's: a dip at its
  frequency, moved by `dispersive_shift` for each level of its transmon and pulled towards its bare
  frequency by a strong tone. A bias that moves its transmon moves its dip, and so does a parked coupler
  near it.

### The direction of a phase

A phase set on the NCO, by `set_ph`, `set_ph_delta` or the sequencer's phase offset, turns the carrier at
the transmon ahead, as Qblox documents, with `phase_direction = "ahead"`, and behind with `"behind"`, which
is what the `Rz` of qblox-scheduler needs. A chip may show either, by which side of its frequency the local
oscillator sits. A phase the NCO accumulates by its frequency turns it the same way under both.

### What it does not do yet

- A stretch between two readings is played once on each operator \|k⟩⟨l\| of dressed states that the
  state the reading before it leaves holds, and kept: played again on that operator, it leaves what it
  left then without being played, and on a density matrix, the sum of what it does to its elements. A
  phase common to its drives only turns what it leaves, and is taken off what is kept. The wait before
  its first pulse is played apart from its pulses. Of what a reading or a wait leaves, a shot goes on
  from the states coherent with one drawn from its populations, by more than 10⁻⁵: over the shots the
  same ensemble, and one state when there is no superposition. After a wait between shots that state
  is most often the ground state. The repetitions of a program that plays its pulses alike each shot,
  as one that resets its NCOs does, then cost a play for each state they start from: one or two for a
  transmon, more for a coupled pair, and three for each superposition of two states. A run played
  again draws anew, so a shot is played again unless its pulses start from a state they were played
  on the first time. A drive's or flux line's phase turns from shot to shot, so a stretch with pulses on a
  cell of two transmons and a coupler that plays is worked out each shot: a CZ chevron takes three to
  seven times as long a shot as a single transmon's measurements. Stepped pulses, a flux pulse or drives that
  overlap, are stepped through sample by sample until a sample has played 64 times alike but for its
  phases. From then on, a sample of a flux pulse alone is taken as a function of its carrier's phase at
  its start, and one of two drives as a function of the second's phase against the first's, the cell
  turned by the first's: its Fourier sum over 16 to 512 evenly spaced phases, the most it needs to be
  within 1e-10 of stepping through it halfway between them, entry by entry. A CZ of 376 ns then plays
  in about 8 ms where stepping took 160. A sample of more pulses is stepped through each time.
- An input that counts triggers on a feedline's input reads its transmons as an acquisition does.
- A chip the twin cannot play, such as a cell of more than three transmons, is an error of the run in
  the cluster's error queue, so that waiting for the run fails, and its feedline's input hears nothing.
- A cell keeps three excitations: three of its transmons excited at once leak to none of their second
  levels.

## How it is checked

- `tests/reference/twin_chip.py` writes what tergite-twin's chip gives for a resonator's transmission and
  for a transmon's populations after drives and waits; the twin gives the same, to 1e-9.
- Resonator spectroscopy, qubit spectroscopy, a Rabi oscillation, a Ramsey fringe on a detuned frame, a
  phase shift under each `phase_direction`, and a T1 decay are OpenQASM 3 programs that qrace-control compiles
  and runs on the twin; each finds the value the chip was given. They are in
  `crates/twin/twin/tests/measurements.rs`, with the chip, wiring and configurations they use.
- `tests/reference/twin_cluster.py` runs a Rabi oscillation, a T1 decay and a Ramsey fringe, as qrace-control
  compiles them, on tergite-twin's own cluster. Read on the twin, every point is the same within the noise of
  its 4000 shots, once one difference is taken out: tergite-twin's readings are about 0.1% lower, as its
  cluster writes them on a scale of 2047 and a driver reads them on one of 2048.
- `tests/reference/coupler_chip.py` writes what tergite-twin's chip gives for a coupler: its frequency,
  the pair it parks, the transmons and resonators its current moves, and the populations of the pair
  after drives and flux pulses. The twin gives the same: the populations to 5e-5, as tergite-twin steps
  a flux pulse more coarsely.
- A coupler spectroscopy, a qubit spectroscopy at three currents of the SPI rack, and a slice of a CZ
  chevron are in `crates/twin/twin/tests/couplers.rs`; each finds what tergite-twin's chip gives.
