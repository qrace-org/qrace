# CZ

`cz_parametrization`, `cz_chevron`, `cz_calibration`, `cz_local_phases` and `cz_rb` tune a coupler's CZ and
measure its fidelity. Each runs for a coupler at its `parking_current`, measuring its control and target
qubit together, each read out in three states: see [Session](../reference/session.md) for how couplers are
run.

A CZ is a pulse on the coupler's flux line at the difference of frequency between |11> and |20> of its
qubits, the control going to 2, or between |11> and |02>. A pulse that takes |11> there and back turns its
phase by pi, and the coupler's ZZ while the pulse plays turns it further: the CZ is the pulse whose sum is
180 degrees.

## The gates

The device file gives each coupler a port, `{coupler}:fl`, and a frame on it, `{coupler}.cz`, at the
coupler's `cz_pulse_frequency`, or 0 before it has one, as qblox-scheduler names them. Its gates are on its
control and target qubit:

| Gate | Is |
| --- | --- |
| `set_cz_frequency(frequency)` | Sets the frame's frequency. |
| `cz_pulse(amplitude, length)` | A pulse of the amplitude and length at the frame: a Gaussian square, rising and falling over 10 ns each with a sigma of 5 ns. |
| `cz` | The coupler's calibrated pulse, at its frequency, whatever the frame played before, then each qubit's frame turned by its local phase. On either order of the qubits, as a CZ is symmetric. Only once the coupler has `cz_pulse_frequency`, `cz_pulse_amplitude` and `cz_pulse_duration`. |

The flux line is a baseband output, a QCM's, whose NCO is the frame's frequency, or an RF output, a
QCM-RF's, brought down by an external mixer, as tergite-tuner's on Tergite's chips, downconverted from
4.4 GHz. For the latter, give the coupler the mixer's local oscillator as `cz_mixer_frequency`. Every
frequency in the configurations, the sweeps and the results, `cz_pulse_frequency` among them, stays what the
coupler sees; the frame plays at `cz_mixer_frequency` less it, the lower sideband, and the hardware
configuration's local oscillator of the output must be within 500 MHz of that. Before a coupler has
`cz_pulse_frequency`, its frame starts where its qubits' frequencies put the transition, as the compiler
takes the sequencer's modulation from where the frame starts; with a qubit's `f01` or `f12` unknown, at
`cz_mixer_frequency` itself.

tergite-tuner plays a `SoftSquarePulse`; OpenPulse has no soft square, so the Gaussian square stands in for
it. OpenPulse cannot reset a frame's phase, so the pulse's carrier phase runs on from shot to shot, as
tergite-tuner's does: a swap there and back does not depend on it. Nor does it depend on the lower sideband
turning the carrier's phase the other way: `cz_phase` and the local phases are measured on the qubits'
frames, around the pulse as played.

## What they measure

Each prepares both qubits in 1, unless it says otherwise, plays the coupler's pulse, and reads both out.

| Node | Sweeps | Runs after |
| --- | --- | --- |
| `cz_parametrization` | Frequencies, a run of each, by amplitudes, at the coupler's `cz_half_duration` | `three_state_discrimination` of both qubits |
| `cz_chevron` | Frequencies around `cz_pulse_frequency`, a run of each, by durations, at `cz_pulse_amplitude` | `cz_parametrization` |
| `cz_calibration` | The chevron's working points, a run of each, by the control in 0 and in 1, by the phase of a Ramsey of the target around the pulse | `cz_chevron` |
| `cz_local_phases` | A Ramsey of the target, then of the control, the other in 0, around the pulse and around a wait as long, by the phase | `cz_calibration` |
| `cz_rb` | Seeds, sequences without and with the CZ after each Clifford, and lengths, a run of each | `cz_local_phases` |

`cz_parametrization`'s frequencies are around the transition's, `|f01(target) - f12(control)|` through
|20>, or `|f01(control) - f12(target)|` through |02> if the coupler's `cz_phase_path` is `via_02`.

## Their settings

| Setting | Node | Is | Default |
| --- | --- | --- | --- |
| `cz_amplitudes` | `cz_parametrization` | The amplitudes, rising, each above 0 and at most 1. | None: the flux line's amplitude that reaches the transition is a chip's, as `punchout`'s amplitudes are. |
| `frequency_start`, `frequency_stop`, `frequency_points` | `cz_parametrization` | The frequencies, from the transition's. | 41 from 10 MHz below to 10 MHz above. tergite-tuner's 28 go from 10 MHz below to 4 MHz above, as its chips move the transition down; a coupler on the qubits' other side moves it up. |
| `frequency_span`, `frequency_points` | `cz_chevron` | The frequencies around `cz_pulse_frequency`. | tergite-tuner's 30 over 6 MHz. |
| `duration_start`, `duration_stop`, `duration_step` | `cz_chevron` | The durations. | tergite-tuner's: from 24 ns in steps of 8 ns to twice `cz_half_duration` and 40 ns. |
| `phase_points` | `cz_calibration`, `cz_local_phases` | How many Ramsey phases. | tergite-tuner's 30 over 420 degrees, and 31 over 360. |
| `seeds`, `number_of_cliffords` | `cz_rb` | As `randomized_benchmarking`'s. | tergite-tuner's 7 seeds, and 0, 1, 2, 3, 4, 8, 16, 32, 48 and 64 Cliffords. |
| `current_span`, `current_points` | `cz_parametrization` | The coupler's currents around `parking_current`: see [Parking](parking.md). | One, `parking_current`. |
| `search`, `coarse_stride` | `cz_parametrization` | How it measures a part of its frequencies, and of its currents where it sweeps many, and every how many the first pass measures: see [below](#the-search). | `coarse`, 4. |
| `repetitions` | each | Shots, in the `all` section. | tergite-tuner's: 128, then 512 for the Ramseys and 500 for `cz_rb`. |

## The search

`cz_parametrization` measures a part of its frequencies, a run of each, as its `search` says, as the
[coupler's nodes](coupler-spectroscopy.md#the-search) do: every `coarse_stride`-th frequency and the last
first, then

| `search` | Then measures |
| --- | --- |
| `grid` | Every frequency, as tergite-tuner does. |
| `coarse` | Every frequency next to a flagged one, until none is left. |
| `adaptive` | The frequency midway between a flagged one and its neighbour, pass by pass. |
| `fit` | The frequencies within `coarse_stride` steps of the centre of a Lorentzian fitted through each frequency's best lead; `coarse` if it does not fit. |

A frequency is flagged whose best lead over the amplitudes, above the -2 of both qubits left in 1, is at
least half the best frequency's. A pulse takes |11> furthest at its resonance, and less the farther it is
from it, so the best point is next to those. Its analysis is the same, of the frequencies measured. Its
first pass and a search that measures most of the frequencies are as the coupler's nodes'. Each search's
point may be a step or three of frequency from the grid's, in the shots' noise.

## What they find

A pair's lead at a point is how far each qubit has gone from 1 to where the swap takes it: the qubit found
in 2 more often goes to 2, the other to 0, so the path is read from the data, where tergite-tuner's
configuration gives it. The lead sums each qubit's share there less its share in 1, from -2 to 2.

| Node | Finds | Stored as |
| --- | --- | --- |
| `cz_parametrization` | The frequency and amplitude whose lead, smoothed with its 8 neighbours weighted 0.05 each and -1 beyond the grid, is highest, if above 1, at the current [Parking](parking.md) says. tergite-tuner weighs the neighbours unevenly. | `cz_pulse_frequency`, `cz_pulse_amplitude`, `parking_current`, `coupler_frequency` |
| `cz_chevron` | Each frequency whose leads, over the durations, fit a cosine of a swing of at least 0.3 and a period known to a tenth, within the durations: the period, in whole nanoseconds of 4, takes |11> there and back. | the lists `cz_working_frequencies`, `cz_working_durations` |
| `cz_calibration` | The working point whose conditional phase, the target's fringe with the control in 1 against in 0, is nearest 180 degrees. | `cz_pulse_frequency`, `cz_pulse_duration`, `cz_phase` |
| `cz_local_phases` | How far the pulse moves each qubit's fringe against the wait, from -180 to 180 degrees: the turn of its frame that undoes it. | `cz_dynamic_control`, `cz_dynamic_target` |
| `cz_rb` | The decay of the share of shots finding both qubits in 0, without and with the CZ, and the CZ's fidelity, `1/4 + 3/4 p_CZ / p`. | `cz_fidelity` |

`cz_phase` is the conditional phase itself, from 0 to 360 degrees, where tergite-tuner stores 180 plus how
far it is from 180. `cz_working_durations` is in seconds, where tergite-tuner's `cz_working_durations_in_ns`
is in nanoseconds, and the chevron's durations include its last, which tergite-tuner's `arange` leaves out.
A pair's lead is its shares in 1 against where the swap takes it, where tergite-tuner's also takes the
third state's away: `cz_parametrization`'s 1 is on this scale. `cz_fidelity` is the ratio of two fitted
decays, unclamped: on a CZ near perfect, the fits' noise can take it a little above 1. `cz_rb` takes the two qubits' shots of a shot together, where tergite-tuner multiplies
each qubit's share in 0, which counts the pair's readout errors as if apart.

## How they fail

`cz_parametrization` fails if no smoothed lead is above 1: no amplitude or frequency takes |11> far enough
in `cz_half_duration`; frequencies or amplitudes of 0 or below are `InvalidInput`. `cz_chevron` fails if no
frequency swaps by 0.3 within the durations. A Ramsey's fringe whose share of 1 swings by less than 0.1
about its mean, a fifth of a full fringe's, has no phase: `cz_calibration` fails if no working point shows
a fringe with the control in 0 and in 1, and `cz_local_phases` if either qubit shows none.
`cz_calibration` stores the nearest to 180 however far, and `cz_phase` says how far. `cz_rb` fails as `randomized_benchmarking` does where its decays are not known.

tergite-tuner sets each coupler to its `parking_current` once, before its coupler nodes. A session ramps each
coupler with a `parking_current` in its state to it when it opens, and its CZ nodes play at it.
`cz_parametrization` sweeps currents around it where its `current_points` says, and stores the one it keeps:
see [Parking](parking.md).

## On the twin

The twin plays the pair and the coupler together while the flux line plays. tergite_v8a's coupler is built
from Chalmers' papers, and mixes their devices: its top above the resonators, as in arXiv:2112.02717 and
2403.00285, whose couplings are weaker; the 77 and 80 MHz couplings of 2503.08645, whose coupler is below its
resonators; the simulated -75 MHz anharmonicity of 2112.02717. It is parked 0.25 flux quanta off its top,
1.06 GHz above q07, which gives the pair about -144 kHz of ZZ. Its qubits are tergite-tuner's q06 and q07,
so its CZ, through |20> of q07, is at 182 MHz: `cz_calibration` finds it at an amplitude of 0.2 and 376 ns,
with a conditional phase within about 10 degrees of 180, as tergite-tuner's configuration gives the V8a's
CZs, of 180 to 424 ns. A numerical simulation of the pair and the coupler under the same pulse agrees: |11>
reaches |20> in about 180 ns.

The swap is narrow in amplitude as well as frequency: at 0.1 it takes over 340 ns, and above 0.3 the
coupler swings near the qubits and the resonance moves and broadens. `cz_parametrization`'s amplitudes are
then close together, 0.025 apart on tergite_v8a, for its smoothed score to find the swap.

two_transmons' qubits are closer, so its CZ is at 80 MHz, below the 100 MHz Chalmers designs for, and its
coupler, below its resonators and parked 0.94 GHz above q07 and 1.24 GHz above q06, gives the pair about
-410 kHz of ZZ. A ZZ while the pulse plays turns |11> on top of the swap: parked 0.47 GHz above q07, about
-1.2 MHz of it turns |11> by about -160 degrees, and no working point near the swap reaches 180, so a
coupler is parked far enough above its qubits.

The conditional phase moves by 100 degrees or more for each MHz near the swap, so `cz_chevron`'s
frequencies need to be about 0.4 MHz apart for `cz_calibration` to find one near 180. At 64 shots, as the
test chips take, `cz_phase` moves by up to 9 degrees from run to run, and the local phases by up to 5.

`cz_rb` runs on the twin: of one seed, lengths up to 32 Cliffords and 32 shots, as the test chips take, adding
about six minutes to the tests; a pair decays by 0.91 to 0.94 a Clifford, and the CZs come out at 0.90 and
0.99. Shorter sequences are refused: up to 4 Cliffords, the decay is not known to within 1 - p. A better CZ needs longer
ones than the default: a pair that decays by 0.98 is refused at up to 64 Cliffords, and known at up to 192. Its analysis
is also tested on data of known decays.
