# Parking

`coupler_dc_spectroscopy` and the currents that `cz_parametrization` sweeps find where a coupler is parked, and
`zz_coupling` measures the ZZ there, as tergite-autocalibration's nodes of those names do. A coupler's `parking_current` in the device
configuration is a first guess, a design value, as tergite-autocalibration's `initial_parking_current`:
the tuner finds the current it parks at.

## The coupler's curve

`coupler_dc_spectroscopy` fits the coupler's frequency against its current to the crossings
[coupler spectroscopy](coupler-spectroscopy.md) found:

```text
f(I) = fmax · (cos²(π (I - Ic) / I0) + d² sin²(π (I - Ic) / I0))^¼ + offset
```

with `d` the asymmetry of its SQUID's junctions: 0 for equal ones, whose curve is `sqrt(|cos|)`, as
tergite-autocalibration's.

It measures nothing: tergite-autocalibration's measures the qubits' and resonators' spectroscopy against
the current again, then fits its crossings. It runs after `qubit_spectroscopy_vs_current`, which runs after
`resonator_spectroscopy_vs_current`, and fits the crossings both stored, `coupler_anticrossing`'s too where
it ran, and the qubits' frequencies at each current. `run_nodes` runs it on what is stored without them.

A crossing of a qubit is at its `f01`. A resonator jumps where the coupler crosses it, and where it crosses
the resonator's qubit, which pushes the qubit and so the resonator: tergite-autocalibration takes each at
the resonator's frequency. Each crossing may be at either, and a curve with a short period may pass the
same crossings with another top: on two_transmons both readings fit four crossings exactly, the
resonators' at a coupler 1.8 GHz higher.

The fit first scores a grid of curves, by period, top current and offset. The periods go from a twelfth of the sweep to
20 sweeps. A curve scores worse the further a found crossing is from it, in steps of the sweep and up to a cap, and for
each crossing it makes within the resonators' sweep that the sweep did not find. The best curve is then fitted by least
squares, each crossing at the level and side of the top that the grid gave it. It is stored only if:

- it passes within three steps of each crossing;
- it makes no crossing within the sweep, beyond its errors from the ends, that the sweep did not find;
- no curve of the grid that scores within 4 of the best, fitted in full, fits within 4 of its chi-square
  beyond two of its errors, nor fails to be fitted;
- where there are pulls, none of the 200 best that score from 4 to 16 behind it, fitted in full, passes the first
  two checks and fits within 4 of its chi-square, times its reduced chi-square where that is more than 1, beyond
  two of its errors. One of these that cannot be fitted is no rival;
- its top is known within 1 GHz, its current within 0.1 mA and its period within a quarter.

The grid is of equal junctions; the least squares fit the curve at each asymmetry from 0 to
`max_asymmetry`, by 0.1, and keep the one of the least chi-square. Its stored errors, and whether they fix
the curve, are widened by how far the curves of the others within 1 of it are, times the reduced
chi-square where it is more than 1; rivals are told apart at its own. The asymmetry shows at the curve's
bottom, which crossings near its top tell little of: an asymmetric SQUID fitted as an equal one stores a
period wrong by more than its errors, and crossings and pulls near the top fit an asymmetry of 0 about as
well as one of 0.3. `max_asymmetry` is 0.2 by default, for junctions designed equal, which fabrication
leaves within a few percent: a coupler designed with unequal ones needs it set from its design, up to 0.6,
or it stores a wrong period. Its curve is then known less well where its sweeps do not reach its bottom.

Otherwise it fails, saying which, and what would tell the curves apart: a sweep over more of the period,
or the qubits measured over the currents.

### The qubits' pull

Far from a crossing the coupler pulls each qubit by their coupling squared over their detuning, so a
qubit's frequency against the current follows the curve's shape, `sqrt(|cos(π (I - Ic) / I0)|)`, whatever
its top and offset: the pull fixes the curve's current and period, and the crossings its top. Where a
qubit's spectroscopy against the current stored its peaks, eight or more over both qubits, four or more of
each, spread over five or more of its steps, the fit uses them too; flatter ones, of a coupler far from
the qubit wherever its peak was found, tell nothing of the shape, and noise of two steps either way spreads
them over four:

- Each cell of the grid also scores worse the less its shape explains each qubit's peaks: by a tenth of their
  chi-square, in steps of the qubit's spectroscopy, or of 100 kHz if the record keeps no step. The reciprocal of the pull is a
  line against the shape. It is fitted at each place where the coupler could cross the qubit, without the peaks that it
  leaves more than 10 steps off: those are near a crossing, or on the coupler's branch.
- The least squares fit each qubit's peaks too, as the qubit's branch of its avoided crossing with the
  coupler, with the qubit's frequency and coupling, again without the peaks left more than 10 steps off,
  each of which then counts as 10 steps off, so that fits that leave out different peaks compare. Its
  errors are as the steps say, or as the residuals scatter where they scatter more.
  The offset is then fitted at 0, -0.15 and -0.3 GHz, as above.
- The grid counts the pulls too coarsely to tell their curves apart: of its cells within 16 of its best,
  the 10 least alike are fitted in full, and the fit starts from the one that fits best.
- Rivals are fitted with the pulls too. More than 40 of them within 4 of the best fail the fit.
- Two crossings are enough.

| Setting | Is | Default |
| --- | --- | --- |
| `max_asymmetry` | The largest asymmetry of the SQUID's junctions fitted, from 0 to below 1. | 0.2. |

| Stored | Is |
| --- | --- |
| `fmax`, `offset` | The scale and offset, in Hz: the top is their sum. |
| `Ic` | The current of the top nearest the crossings' middle, in amperes. |
| `I0` | The period, in amperes. |
| `asymmetry` | The SQUID's, `d`. |

Each with its error, `_error`. The offset is a transmon's, less its charging energy, from 0.3 GHz below 0
to 0. Where the crossings are at three levels or more, five or more of them, it is fitted; otherwise the
curve is fitted at 0, -0.15 and -0.3 GHz, the middle one is kept, and how far the others are is added to
the errors. The top and its current are known regardless; the period less. With two_transmons' resonators
swept over ±2.8 mA, and tergite_v8a's over its own, the curves found hold the chips' within twice their
errors.

It fails with fewer than 4 crossings, or 2 with the pulls. Given each crossing to its sweep's step, over
couplers of many tops, periods and currents, swept over ±3 mA, it stores each one's curve, or none: from
the crossings alone, 100 of 150; with the qubits' peaks, as a sweep of tergite-tuner's 6 MHz that
[follows them](coupler-spectroscopy.md#following-a-qubit) finds them, 141, and 135 with the peaks moved by up to two steps, none wrong: a curve is right within two of its
errors, or four with the moved peaks. On the twin, a coupler of a
period of 2.5 mA, whose crossings near each top are a few steps apart, and one whose junctions are unequal
by 0.3, fitted with a `max_asymmetry` of 0.6, swept over ±3 mA, store their curve or none. tergite_v8a's resonators swept over
tergite-tuner's -1 to 0.95 mA jump at four currents through which two curves fit; its qubits' spectroscopy
against the current tells which.

## The parking current

`cz_parametrization` sweeps the coupler's current, as tergite-autocalibration's: `current_points` currents
over `current_span` around `parking_current`, one by default. At each current it measures its frequencies
by amplitudes, as [the CZ's](cz.md) at one, and smooths each current's leads as there. It keeps the current
whose best smoothed lead, averaged with its neighbours' at half the weight, is highest, and the frequency
and amplitude of that lead: tergite-autocalibration keeps the best of all, which, where the CZ works over
many currents, is one current's draw of the shots' noise. tergite-autocalibration's fine sweep is 6
currents over 10 µA, its broad 14 over about 90 µA.

| Setting | Is | Default |
| --- | --- | --- |
| `current_span`, `current_points` | The currents, in amperes, evenly over the span around `parking_current`. | One, `parking_current`. |

| Stored | Is |
| --- | --- |
| `parking_current` | The current kept. |
| `coupler_frequency` | The coupler's frequency there, from `coupler_dc_spectroscopy`'s curve, once it has one. tergite-autocalibration computes it and does not store it. |

From a parking current 40 µA off the test chips' design, 0 A, the broad sweep parks two_transmons at
78.5 µA and tergite_v8a at 1.5 µA, where their CZs benchmark at 0.925 and 0.986. These are the two test
chips with a CZ: three_transmons has no CZ configured. The DAC sets a current to its step, 0.76 µA.

Its [search](cz.md#the-search) of many currents is in two rounds. The first measures every
`coarse_stride`-th current and the last, or more of them where those would be fewer than 5, at every
`coarse_stride`-th frequency, and finds the current that the analysis would keep. The second searches the frequencies at the currents less than `coarse_stride` steps
from that one, and the analysis keeps one of these. Of 14 currents it measures 5 at the search's frequencies,
in half to a third of the grid's time, and its CZ scores within 0.05 of the grid's. tergite-autocalibration measures
every frequency at every current, as `grid` does.

### After a coupler is parked elsewhere

Once a node stores a coupler's `parking_current`, the session ramps it there. Its qubits' frequencies move
with it, by the coupler's dispersive shift, so every node of its qubits is no longer calibrated, nor the
nodes of their couplers that measure at or around a parking current, but the node that found it. The
coupler is ramped before the state stores the current, at its DAC's ramp, and not at all if the current
is beyond the DAC's `max_current`: the node then fails. A tune then starts its nodes again from the first,
calibrating the qubits at the new current before the nodes after; a coupler's node waits for its qubits to
be calibrated for every qubit node it runs after, so none runs where one of its qubits failed to be: on tergite_v8a, without it, a park 30 µA from where the qubits were calibrated leaves `cz_rb`'s
sequences no decay to fit. tergite-autocalibration calibrates at the new current in its next run.

## The ZZ

`zz_coupling` measures how far the control qubit's frequency moves with the target in 1: a Ramsey of the
control with the target in 0, then with it in 1 after an X, at each of tergite-autocalibration's fine
currents around `parking_current`. It runs after `n_rabi_oscillations` of both qubits.

| Setting | Is | Default |
| --- | --- | --- |
| `current_span`, `current_points` | The currents. | tergite-autocalibration's 6 over 10 µA. |
| `detunings`, `delays` | As `ramsey_correction`'s. | tergite-autocalibration's: 6 detunings from -2.1 MHz, 0.8 MHz apart; 22 delays from 4 ns, 96 ns apart. |
| `repetitions` | Shots. | 1024. |

| Stored | Is |
| --- | --- |
| `zz_coupling` | The ZZ, in Hz, the control's frequency with the target in 1 less in 0, at `parking_current`, between the currents around it. tergite-autocalibration stores the last current's. |

The fit also gives each current's, `zz_couplings`. It fails where a Ramsey does, as where the ZZ is near
half the detunings' span or beyond: the fringes with the target in 1 then show too few turns. Both qubits are read
out after the Ramsey, so that the target's readout does not overlap it.

A pair with ZZ has each qubit's Ramsey, run at once as `ramsey_correction` runs them, beat at it, as each
qubit's frequency follows the other's state: on the twin with its static ZZ, `ramsey_correction` of both
fails. The test chips leave the static ZZ out for that, and for their speed; `zz_coupling`'s test
calibrates the qubits without it, then measures the ZZ on the twin with it: -145 kHz on tergite_v8a, whose
chip gives -144 kHz, and -419 kHz on two_transmons, whose gives -410 kHz.

`cz_parametrization`'s and `zz_coupling`'s `current_span` and `current_points` are checked when the session
opens, for each coupler with a `parking_current`.
