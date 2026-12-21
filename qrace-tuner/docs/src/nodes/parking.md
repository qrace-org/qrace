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
the current again, then fits its crossings. It runs after `resonator_spectroscopy_vs_current`, and takes
the crossings `coupler_anticrossing` or `qubit_spectroscopy_vs_current` stored too, where they ran: a
qubit's spectroscopy fails where the coupling pushes the qubit out of its span, as on the test chips.

A crossing of a qubit is at its `f01`. A resonator jumps where the coupler crosses it, and where it crosses
the resonator's qubit, which pushes the qubit and so the resonator: tergite-autocalibration takes each at
the resonator's frequency. The fit tries each crossing at either, and keeps the curve that crosses no
qubit or resonator, within the resonators' sweep, where its resonator did not jump; then the least squares.
On two_transmons both readings fit four crossings exactly, the resonators' at a coupler 1.8 GHz higher:
only the sweep tells them apart.

| Stored | Is |
| --- | --- |
| `fmax`, `offset` | The scale and offset, in Hz: the top is their sum. |
| `Ic` | The current of the top nearest the crossings' middle, in amperes. |
| `I0` | The period, in amperes. |

The offset is a transmon's, less its charging energy: from 0.5 GHz below 0 to 0. With crossings at fewer
than three frequencies it is not known apart from the scale, and is 0, tergite-autocalibration's first
guess; the top, `Ic` and `I0` are known regardless. On the test chips the top is within 0.06 GHz, `Ic`
within 20 µA and `I0` within 3%.

It fails with fewer than 4 crossings, or more than 8 of resonators.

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
-5.5 µA and tergite_v8a at 8.5 µA, where their CZs benchmark at 0.78 and 0.85.

Its search measures each frequency at every current: a frequency is flagged by its best lead over the
currents and amplitudes. tergite-autocalibration measures every frequency at every current; a broad sweep
costs as many currents of the search's frequencies.

### After a coupler is parked elsewhere

Once a node stores a coupler's `parking_current`, the session ramps it there. Its qubits' frequencies move
with it, by the coupler's dispersive shift, so every node of its qubits is no longer calibrated, nor the
nodes of their couplers that measure at or around a parking current, but the node that found it. A tune
then starts its nodes again from the first, calibrating the qubits at the new current before the nodes
after: on tergite_v8a, without it, a park 30 µA from where the qubits were calibrated leaves `cz_rb`'s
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

The fit also gives each current's, `zz_couplings`. It fails where a Ramsey does. Both qubits are read
out after the Ramsey, so that the target's readout does not overlap it.

A pair with ZZ has each qubit's Ramsey, run at once as `ramsey_correction` runs them, beat at it, as each
qubit's frequency follows the other's state: on the twin with its static ZZ, `ramsey_correction` of both
fails. The test chips leave the static ZZ out for that, and for their speed; `zz_coupling`'s test
calibrates the qubits without it, then measures the ZZ on the twin with it: -145 kHz on tergite_v8a, whose
chip gives -144 kHz, and -419 kHz on two_transmons, whose gives -410 kHz.
