# ro_amplitude_three_state_optimization

Finds the readout amplitude whose single shots tell each qubit's states 0, 1 and 2 apart best, and the
boundaries that tell them apart there. It runs after `ro_frequency_three_state_optimization`, and reads out
at `extended_clock_freqs:readout_3state_opt`.

## What it measures

Single shots of each state, at each amplitude of an outer sweep, `ro_amplitudes`, that sets
`measure:pulse_amp`. The dataset keeps every shot.

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `amplitude_lowest` | The lowest amplitude, as a multiple of `measure:pulse_amp`. | 0.4, tergite-tuner's. |
| `amplitude_highest` | The highest, as a multiple of it. | 1.4, tergite-tuner's. |
| `amplitude_points` | How many amplitudes, from 1 to 1,000. | 30, tergite-tuner's. |
| `repetitions` | Shots of each state at each amplitude, in the `all` section. | 1000, tergite-tuner's. |

## What it finds

At each amplitude, scikit-learn's linear discriminant of the three states' shots
([`discriminant::fit_three`](../reference/fitting.md)) and its assignment fidelity, the mean share of each
state's shots read as it. `pulse_amp`, stored as `measure_3state_opt:pulse_amp`, is the lowest amplitude
of the highest fidelity, as numpy's argmax. Its boundaries are stored as
[`three_state_discrimination`](three-state-discrimination.md)'s, and `inv_cm_opt` 0, as tergite-tuner's,
whose export reads it.

The highest amplitude of the sweep may be the best, as it is on the test chips: the fidelity may still rise
beyond it, so a caller whose qubit reads best there widens `amplitude_highest`. The node does not fail
there, as tergite-tuner's does not.

## How it fails

An amplitude whose shots are read as their states half the time or less, where chance is a third, is passed
over; if every one is, it is `AnalysisFailed`. Fewer than 10 shots of each state, shots that are not finite or
that do not spread over the IQ plane are `InvalidInput` or `AnalysisFailed`.

## On the twin

`three_transmons`' noise needs amplitudes up to 3 times the readout's: its fidelity is still rising at 1.4.
