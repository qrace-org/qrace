# Coupler spectroscopy

`resonator_spectroscopy_vs_current`, `coupler_anticrossing` and `qubit_spectroscopy_vs_current` find the
currents at which a coupler crosses each of its qubits. Each runs for a coupler, measuring its control and
target qubit at each of its currents: see [Session](../reference/session.md) for how the currents are set
and put back.

## What they measure

`resonator_spectroscopy_vs_current` is `resonator_spectroscopy` of each qubit's resonator, around its
calibrated frequency, at each current. It runs once both qubits are calibrated for `resonator_spectroscopy`.

`coupler_anticrossing` is `qubit_01_spectroscopy` of each qubit at its `spec:spec_ampl_optimal`, around its
calibrated frequency, at each current. It runs once both are calibrated for `qubit_01_spectroscopy`.
`qubit_spectroscopy_vs_current` is the same after `resonator_spectroscopy_vs_current`, as in
tergite-tuner. The spectroscopy pulse lasts `spec:spec_duration`, which the device configuration gives so
that both nodes play it.

The dataset names each qubit by its coupler and itself, `yq06_q07_q06`, over `dc_currents` and the node's
sweeps; its attributes give its `coupler`, `qubit` and `role`, `control` or `target`.

## Their settings

| Setting | Is | Default |
| --- | --- | --- |
| `current_start`, `current_stop`, `current_points` | The currents, in amperes, evenly from the start to the stop. A coupler's own section gives its own. | tergite-tuner's: 40 from -1 mA to 0.95 mA for the resonators, 50 from -2 mA to 1.92 mA for the qubits. |
| `frequency_span`, `frequency_points` | The frequencies around each qubit's resonator or transition. | The resonators' are one chip's: the node configuration gives them. The qubits' are tergite-tuner's 71 over 6 MHz. |
| `repetitions` | How many times the program runs, in the `all` section. | 1024, tergite-tuner's. |
| `search`, `coarse_stride` | How they measure a part of the currents, and every how many the first pass measures: see [below](#the-search). `grid` measures them all, as tergite-tuner does. | `fit` for `resonator_spectroscopy_vs_current`, `coarse` for the others; 4. |

Couplers measured together sweep as many currents. A qubit's spectroscopy plays one amplitude, its
`spec:spec_ampl_optimal`.

## The search

The grid of currents is the slowest part of a tune-up, here as in tergite-tuner. These nodes measure a part
of it, as their `search` says. The analysis is the same, of the currents measured: it reads a crossing only
between currents with no unmeasured current of the grid between them.

| `search` | Measures |
| --- | --- |
| `grid` | Every current, as tergite-tuner does. |
| `coarse` | Every `coarse_stride`-th current and the last, rising; then, pass by pass, every current between two neighbours that are flagged, until none is. |
| `adaptive` | One rising sweep: a step of the grid where a level moves by more than a quarter of the jump the analysis looks for, `coarse_stride` steps where none does. A stride a level jumps across against its trend, or is lost in, is filled in before the sweep goes on; then, as `coarse`, any interval still flagged. |
| `fit` | Every `coarse_stride`-th current and the last, rising; then, falling, those within `coarse_stride` steps of each crossing the coupler's fitted SQUID curve predicts. `coarse` if it does not fit. |

A coupler's current ramps slowly: at tergite-tuner's 40 µA/s, 4 mA take 100 s, more than a resonator's
spectroscopy at a current. A pass back over the currents can cost more than the currents it saves, which
`adaptive`'s one sweep avoids. Each pass starts from the end of its currents nearer the last one set, and the
currents are put back once, after the last.

Each finds what the whole grid finds on the test chips, measuring these points in these times on the twin,
whose current ramps at 10 mA/s unless the row says (`tests/searches.rs`):

| Chip, node | `grid` | `coarse` | `adaptive` | `fit` |
| --- | --- | --- | --- | --- |
| two_transmons, `resonator_spectroscopy_vs_current` | 43, 31 s | 36, 27 s | 37, 41 s | 22, 16 s |
| the same, at tergite-tuner's 40 µA/s | 43, 241 s | 36, 341 s | 37, 355 s | 22, 226 s |
| tergite_v8a, `resonator_spectroscopy_vs_current` | 43, 45 s | 40, 43 s | 42, 60 s | 30, 32 s |
| three_transmons, `coupler_anticrossing` | 50, 142 s | 23, 67 s | 24, 63 s | 40, 98 s |
| two_transmons, `coupler_anticrossing`, where the grid finds no crossing | 43, 77 s | 34, 61 s | 34, 60 s | 40, 70 s |
| two_transmons, `cz_parametrization` | 21, 72 s | 12, 47 s | 11, 43 s | 13, 49 s |
| tergite_v8a, `cz_parametrization` | 41, 249 s | 20, 117 s | 20, 114 s | 18, 102 s |

`resonator_spectroscopy_vs_current` fits by default: it measures fewest, and is the only search cheaper than
the grid at tergite-tuner's ramp, as it goes over the currents once each way. A qubit's peak moves by whole
steps of its frequencies, too coarse to fit the coupler's curve from, so the qubit nodes search coarsely; a
qubit's spectroscopy at a current takes longer than a resonator's, so the ramp of `coarse`'s second pass
costs less of what it saves, which a chip must show (prototype 13). `cz_parametrization` searches coarsely:
on tergite_v8a `adaptive`'s and `fit`'s points are 0.5 to 1 MHz from the grid's, in the shots' noise.

The coupler pushes a level, a qubit or through it its resonator, by its coupling squared over their
detuning: the level follows the coupler's trend on either side of a crossing and jumps against it across
one. Two neighbours are flagged where a frequency is not found at either; where the frequency changes
between them against the trend on both sides; or where the trend turns between their two sides and neither
is such a jump, as near the coupler's top, which may cross a level twice between two currents. A change
counts if it is more than a quarter of the jump the analysis looks for over the neighbours' distance in
steps of the grid: a crossing whose jump between neighbouring currents the analysis finds changes the
frequency across a wider interval around it by at least that jump over its width.

`fit` fits one over each level's push, the coupler's curve scaled and offset, to a SQUID's,
`top · sqrt(|cos φ| sqrt(1 + d² tan² φ))` with `φ = π (I - centre) / period`: over a grid of the centre,
period and asymmetry `d`, with the scale and offset of each by linear least squares. The pushes fix the
curve only up to its scale and offset, which leave its crossings where they are. A crossing the fit does not
predict is not measured, so a chip whose coupler is not a SQUID's, or a first pass too coarse to show its
curve, may lose one.

## What they find

Each current's frequency: the resonator's fitted dip, as `resonator_spectroscopy`'s, or the qubit's peak,
where it stands six times the noise above the rest of its sweep.

A resonator's crossing is where its frequency jumps, as tergite-tuner's `find_crossing_currents`: the
currents between which it changes by more than 0.75% of the span, gathered into groups no wider than 10
steps of the current, each crossing its group's mean. These are tergite-tuner's 30 kHz and 0.5 mA at its
sweep, scaled with the sweep. A resonator jumps where the coupler crosses its qubit, and, where the
coupler's top is above the resonators, as on Chalmers' chips, where the coupler crosses the resonator
itself: its list holds both, as tergite-tuner's does.

A qubit's crossing is where its peak goes from one side of its median frequency to the other by at least
4 steps of tergite-tuner's 71 frequencies over 6 MHz, as a part of the span, or 4 steps of this sweep's if
they are coarser, between neighbouring currents where it is found: the coupler pulls the qubit one way as
it nears, and the other way past it. tergite-tuner's jump of a third of the span misses a crossing that
pulls each side by less, as a weakly coupled coupler's does, or one whose qubit is lost at the crossing
itself. A finer sweep keeps the jump, so the drift of the qubit's tails across its median is not taken
for one. Those within 4 steps of the current, tergite-tuner's 0.3 mA of 80 µA, are one crossing.

| Fit | Stored as | Is |
| --- | --- | --- |
| `control_resonator_crossing_points`, `target_resonator_crossing_points` | the same, in the coupler's record | The currents at which each resonator jumps, in amperes. |
| `control_qubit_crossing_points`, `target_qubit_crossing_points` | the same, in the coupler's record | The currents at which each qubit jumps, in amperes. |

Each is a list, which may be empty: a fit `name[]`, its length, and a fit `name[i]` of each crossing in
a run's fits. A coupling too weak to move a resonator past the jump leaves its list empty, and
`coupler_anticrossing` finds the crossings by the qubits.

## How it fails

The coupler pushes a qubit away as it nears, by up to its coupling at the crossing, and to the other side
past it, so a qubit spectroscopy holds the qubit on both sides of a crossing only if its span is wider than
about twice the coupling. A qubit lost from the span through to an end of the sweep, with no crossing
found, is `AnalysisFailed`, where tergite-tuner stores none: the span is too narrow for the coupling, or
the sweep ends before the qubit comes back. A qubit lost at a current inside the sweep, and found again on
the same side, has no crossing there. A qubit with no
peak at any current fails too, as does a resonator with no dip at any current. A failing qubit or
resonator fails the coupler, so its other qubit's crossings are not stored either. A dataset of a qubit
spectroscopy of more than one amplitude is `InvalidInput`. Currents beyond the DAC's `max_current`, and couplers measured together with
different numbers of currents, are `InvalidInput` before anything runs.

## On the twin

The coupler's frequency follows its SQUID's flux, and its qubits move with it through their couplings. On
two_transmons, coupled at 70 and 75 MHz, `resonator_spectroscopy_vs_current` finds each crossing within a
step or two of the current, and `coupler_anticrossing`, at tergite-tuner's 6 MHz, loses each qubit about
0.5 mA before its crossing and fails. On three_transmons, a chain coupled at 8 to 10 MHz, it finds each
crossing within 10 µA, where tergite-tuner's jump of 2 MHz finds none. On tergite_v8a, whose coupler crosses the resonators too,
`resonator_spectroscopy_vs_current` finds the crossings of both within a step.
