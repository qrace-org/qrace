# Parking

`coupler_dc_spectroscopy`, `cz_parametrization`'s currents and `zz_coupling` find where a coupler is parked,
as tergite-autocalibration's nodes of those names do. A coupler's `parking_current` in the device
configuration is a first guess, a design value, as tergite-autocalibration's `initial_parking_current`:
the tuner finds the current it parks at.

## The coupler's curve

`coupler_dc_spectroscopy` fits the coupler's frequency against its current to the crossings
[coupler spectroscopy](coupler-spectroscopy.md) found:

```text
f(I) = fmax · sqrt(|cos(π (I - Ic) / I0)|) + offset
```

It measures nothing: tergite-autocalibration's measures the qubits' and resonators' spectroscopy against
the current again, then fits its crossings. It runs after `qubit_spectroscopy_vs_current`, which runs after
`resonator_spectroscopy_vs_current`, and fits the crossings both stored, `coupler_anticrossing`'s too where
it ran, and the qubits' frequencies at each current. `run_nodes` runs it on what is stored without them.

A crossing of a qubit is at its `f01`. A resonator jumps where the coupler crosses it, and where it crosses
the resonator's qubit, which pushes the qubit and so the resonator: tergite-autocalibration takes each at
the resonator's frequency. Each crossing may be at either, and a curve with a short period may pass the
same crossings with another top: on two_transmons both readings fit four crossings exactly, the
resonators' at a coupler 1.8 GHz higher.

The fit first scores a grid of curves, by period, from a twelfth of the sweep to 20 sweeps, top current and
offset: each crossing's distance, in steps of the sweep, to the nearest level the curve crosses there,
capped, and each crossing the curve makes within the resonators' sweep that the sweep did not find. Then it
fits the best by least squares, each crossing at the level and side of the top the grid gave it. It stores
the curve only if:

- it passes within three steps of each crossing;
- it makes no crossing within the sweep, beyond its errors from the ends, that the sweep did not find;
- no curve of the grid unlike it, beyond three of its errors, scores within 4 of the best;
- its top is known within 1 GHz, its current within 0.1 mA and its period within a quarter.

Otherwise it fails, saying which, and what would tell the curves apart: a sweep over more of the period,
or the qubits measured over the currents.

### The qubits' pull

Far from a crossing the coupler pulls each qubit by their coupling squared over their detuning, so a
qubit's frequency against the current follows the curve's shape, `sqrt(|cos(π (I - Ic) / I0)|)`, whatever
its top and offset: the pull fixes the curve's current and period, and the crossings its top. Where a
qubit's spectroscopy against the current stored its peaks, eight or more over both qubits, four or more of
each, the fit uses them too:

- The grid adds to each cell's score how badly the cell's shape explains each qubit's peaks, a tenth of
  their chi-square in steps of the qubit's spectroscopy, which a peak is known to, as a crossing is to the
  step of its sweep; 100 kHz, about tergite-tuner's, where the record keeps none: one over the pull is a line in the
  shape, through the qubit's frequency, fitted at each place along the shape where the coupler would cross
  it, without the peaks it leaves more than 10 steps off, near a crossing or on the coupler's branch.
- The least squares fit each qubit's peaks too, as the qubit's branch of its avoided crossing with the
  coupler, with the qubit's frequency and coupling, again without the peaks left more than 10 steps off.
  The offset is then fitted at 0, -0.15 and -0.3 GHz, as above.
- A curve unlike the best scores within 4 of it is fitted in full with the pulls too, and is a rival only
  if it fits within 4 of the best's chi-square, beyond two of the best's errors, or the fit cannot settle
  it. More than 40 such curves fail the fit.
- Two crossings are enough.

| Stored | Is |
| --- | --- |
| `fmax`, `offset` | The scale and offset, in Hz: the top is their sum. |
| `Ic` | The current of the top nearest the crossings' middle, in amperes. |
| `I0` | The period, in amperes. |

Each with its error, `_error`. The offset is a transmon's, less its charging energy, from 0.3 GHz below 0
to 0. Where the crossings are at three levels or more, five or more of them, it is fitted; otherwise the
curve is fitted at 0, -0.15 and -0.3 GHz, the middle one is kept, and how far the others are is added to
the errors. The top and its current are known regardless; the period less. With two_transmons' resonators
swept over ±2.8 mA, and tergite_v8a's over its own, the curves found hold the chips' within twice their
errors.

It fails with fewer than 4 crossings, or 2 with the pulls. Given each crossing to its sweep's step, over
couplers of many tops, periods and currents, swept over ±3 mA, it stores each one's curve, or none: from
the crossings alone, 100 of 150; with the qubits' peaks, within tergite-tuner's 6 MHz, 128, and 130 with
the peaks moved by up to two steps, none wrong. That is the fit's: the crossings the resonators' and
qubits' spectroscopy finds are less exact, and close ones merge, so on the twin a coupler of a short
period still stores a wrong curve (see the [roadmap](../ROADMAP.md)). tergite_v8a's resonators swept over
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
-5.5 µA and tergite_v8a at 8.5 µA, where their CZs benchmark at 0.78 and 0.85. These are the two test
chips with a CZ: three_transmons has no CZ configured. The DAC sets a current to its step, 0.76 µA.

Its search measures each frequency at every current: a frequency is flagged by its best lead over the
currents and amplitudes. tergite-autocalibration measures every frequency at every current; a broad sweep
costs as many currents of the search's frequencies.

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
