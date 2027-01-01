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
tergite-tuner, but follows each qubit as the coupler pulls it: see [below](#following-a-qubit). The
spectroscopy pulse lasts `spec:spec_duration`, which the device configuration gives so that both nodes play
it.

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
| `fit` | Every `coarse_stride`-th current and the last, rising; then, falling, those within `coarse_stride` steps of each crossing the coupler's fitted SQUID curve predicts; then on as `coarse`, for a crossing it did not predict. `coarse` if it does not fit. |

A coupler's current ramps slowly: at tergite-tuner's 40 µA/s, 4 mA take 100 s, more than a resonator's
spectroscopy at a current. A pass back over the currents can cost more than the currents it saves, which
`adaptive`'s one sweep avoids. Each pass starts from the end of its currents nearer the last one set, and the
currents are put back once, after the last.

A search's first pass measures at least five points: a `coarse_stride` wider than a quarter of the sweep is
narrowed to that, as with fewer a level shows no trend, and the search would find nothing where the grid
finds crossings. A coupler whose SQUID's period is short, a third of the sweep, moves the levels across most
of it: a search then measures most of the grid, and its crossings, as the grid's own from one run to the
next, depend on the shots' noise. Couplers measured together take one `search` and one
`coarse_stride`: a round that gives them differently is refused.

Each finds the crossings the whole grid finds on the test chips, each within half a step of the grid's, as a
crossing is the mean of its group of currents and a search measures fewer of them. These are the points and
times of each, from the same start, each on a fresh twin, as a twin keeps what it has played, with
`tests/searches.rs`'s currents and shots, the twin's current ramping at 10 mA/s unless the row says, and the
tests run side by side:

| Chip, node | `grid` | `coarse` | `adaptive` | `fit` |
| --- | --- | --- | --- | --- |
| two_transmons, `resonator_spectroscopy_vs_current` | 43, 41 s | 36, 35 s | 40, 55 s | 22, 21 s |
| the same, at tergite-tuner's 40 µA/s, without the coupler's T1 | 43, 241 s | 36, 341 s | 37, 355 s | 22, 226 s |
| tergite_v8a, `resonator_spectroscopy_vs_current` | 43, 61 s | 39, 56 s | 42, 78 s | 30, 41 s |
| three_transmons, `coupler_anticrossing` | 50, 179 s | 23, 83 s | 24, 78 s | 40, 121 s |
| two_transmons, `coupler_anticrossing`, where the grid finds no crossing | 43, 98 s | 34, 76 s | 34, 75 s | 40, 87 s |
| two_transmons, `cz_parametrization` | 21, 19 s | 12, 14 s | 11, 13 s | 13, 14 s |
| tergite_v8a, `cz_parametrization` | 41, 53 s | 20, 28 s | 20, 28 s | 18, 26 s |

`resonator_spectroscopy_vs_current` fits by default: on the test chips it measures fewest, and is the only
search cheaper than the grid at tergite-tuner's ramp, as it goes over the currents once each way. A coupler
that crosses its resonators weakly, or not at all, gives `fit` too little to predict from, and it then
measures about as much as `coarse`, most of the grid. A qubit's peak moves by whole
steps of its frequencies, too coarse to fit the coupler's curve from, so the qubit nodes search coarsely; a
qubit's spectroscopy at a current takes longer than a resonator's, so the ramp of `coarse`'s second pass
costs less of what it saves. `cz_parametrization` searches coarsely:
on tergite_v8a the searches' points may be 0.5 to 1.5 MHz from the grid's, and at the next amplitude, in
the shots' noise.

The coupler pushes a level, a qubit or through it its resonator, by its coupling squared over their
detuning: the level follows the coupler's trend on either side of a crossing and jumps against it across
one. Two neighbours are flagged where a frequency is not found at either; where the frequency changes
between them against the trend on both sides; or where the trend turns between their two sides and neither
is such a jump, as near the coupler's top, which may cross a level twice between two currents. A change
counts if it is more than a quarter of the jump the analysis looks for over the neighbours' distance in
steps of the grid: a crossing whose jump between neighbouring currents the analysis finds changes the
frequency across a wider interval around it by at least that jump over its width.

`fit` fits a SQUID's curve, with a scale and an offset, to the reciprocal of each level's push:
`top · sqrt(|cos φ| sqrt(1 + d² tan² φ))` with `φ = π (I - centre) / period`: over a grid of the centre,
period and asymmetry `d`, with the scale and offset of each by linear least squares. The pushes fix the
curve only up to its scale and offset, which leave its crossings where they are. A crossing the fit does not
predict is not measured, so a chip whose coupler is not a SQUID's, or a first pass too coarse to show its
curve, may lose one.

### Following a qubit

Near a crossing the coupler pulls a qubit further than half of 6 MHz. `qubit_spectroscopy_vs_current` therefore
centres its frequencies, at each current, on the qubit's peak at the nearest current measured, or on its
calibrated frequency where it was lost there. Past a crossing the qubit is on the other side, where only the
currents after it lead: once the search is done, each current at which a qubit was lost is measured again around
the peak of the current before it or after it, if that is somewhere new. A current whose peak is at an end of its
frequencies is measured again around that end, as the peak may be the tail of one outside them.

The span and the step at each current stay as they are set. The dataset's frequencies are all those measured at
any current, and its values are NaN at those that their own current did not measure. With `search` at `grid` the
frequencies follow no qubit.

## What they find

Each current's frequency: the resonator's fitted dip, as `resonator_spectroscopy`'s, or the qubit's peak,
where it stands six times the noise above the rest of its sweep.

A resonator's crossing is where its frequency jumps, as tergite-tuner's `find_crossing_currents`: the
currents between which it changes by more than 0.75% of the span, gathered into groups of jumps one after
another, no wider than 10 steps of the current, each crossing its group's mean. These are tergite-tuner's
30 kHz and 0.5 mA at its sweep, scaled with the sweep. tergite-tuner gathers every jump within the width of
a group's first: a coupler of a short period crosses its resonator and its qubit a few steps apart near
each top, and the two then merge into one between them, through which a wrong curve fits. A resonator jumps where the coupler crosses its qubit, and, where the
coupler's top is above the resonators, as on Chalmers' chips, where the coupler crosses the resonator
itself: its list holds both, as tergite-tuner's does.

A qubit's crossing is where its peak goes from one side of its median frequency to the other by at least
4 steps of tergite-tuner's 71 frequencies over 6 MHz, as a part of the span, or 4 steps of this sweep's if
they are coarser, between neighbouring currents where it is found: the coupler pulls the qubit one way as
it nears, and the other way past it. tergite-tuner's jump of a third of the span misses a crossing that
pulls each side by less, as a weakly coupled coupler's does, or one whose qubit is lost at the crossing
itself. A finer sweep keeps the jump, so the drift of the qubit's tails across its median is not taken
for one, and neither is a change that goes on from one current to the next, as a growing pull's does: a crossing
throws the qubit back. Those within 4 steps of the current, tergite-tuner's 0.3 mA of 80 µA, are one crossing.

| Fit | Stored as | Is |
| --- | --- | --- |
| `control_resonator_crossing_points`, `target_resonator_crossing_points` | the same, in the coupler's record | The currents at which each resonator jumps, in amperes. |
| `resonator_sweep_currents` | the same, in the coupler's record | The lowest and the highest current of the sweep and its step, in amperes, which `coupler_dc_spectroscopy` reads. |
| `control_qubit_crossing_points`, `target_qubit_crossing_points` | the same, in the coupler's record | The currents at which each qubit jumps, in amperes. |
| `control_qubit_currents`, `control_qubit_frequencies`, `target_qubit_currents`, `target_qubit_frequencies` | the same, in the coupler's record | Each current at which the qubit's peak is found, in amperes, and its frequency there, in Hz: how far the coupler pulls it, which `coupler_dc_spectroscopy` fits the coupler's curve to. tergite-autocalibration keeps them in its dataset only. |
| `control_qubit_frequency_step`, `target_qubit_frequency_step` | the same, in the coupler's record | The step of the qubit's frequencies, in Hz, which each peak is known to. |

Each is a list, which may be empty: a fit `name[]`, its length, and a fit `name[i]` of each crossing in
a run's fits. A coupling too weak to move a resonator past the jump leaves its list empty, and
`coupler_anticrossing` finds the crossings by the qubits.

## How it fails

The coupler pushes a qubit away as it nears, by up to its coupling at the crossing, and to the other side
past it, so a qubit spectroscopy holds the qubit on both sides of a crossing only if its span is wider than
about twice the coupling. A qubit lost from the span through to an end of the sweep may have been crossed
beyond where it was lost: its crossings found are stored, as tergite-tuner's, and its frequencies where it
was found, which `coupler_dc_spectroscopy` fits as the coupler's pull. A qubit lost at a current inside
the sweep, and found again on the same side, has no crossing there. A qubit with no peak at any current
fails, as does a resonator with no dip at any current. A failing qubit or
resonator fails the coupler, so its other qubit's crossings are not stored either. A dataset of a qubit
spectroscopy of more than one amplitude is `InvalidInput`. Currents beyond the DAC's `max_current`, and couplers measured together with
different numbers of currents, are `InvalidInput` before anything runs.

## On the twin

The coupler's frequency follows its SQUID's flux, and its qubits move with it through their couplings. On
two_transmons, coupled at 70 and 75 MHz, `resonator_spectroscopy_vs_current` finds each crossing within a
step or two of the current, and `coupler_anticrossing`, at tergite-tuner's 6 MHz, loses each qubit about
0.5 mA before its crossing, and keeps its frequencies up to there. On three_transmons, a chain coupled at 8 to 10 MHz, it finds each
crossing within 10 µA, where tergite-tuner's jump of 2 MHz finds none. On tergite_v8a, whose coupler crosses the resonators too,
`resonator_spectroscopy_vs_current` finds the crossings of both within a step.
