# three_state_discrimination

Finds the boundaries that tell each qubit's shots in 0, 1 and 2 apart, at its three-state readout. It runs
after `ro_amplitude_three_state_optimization`, and reads out at `extended_clock_freqs:readout_3state_opt`
and `measure_3state_opt:pulse_amp`.

## What it measures

1000 single shots of each state, tergite-tuner's, prepared as in
[`ro_frequency_three_state_optimization`](ro-frequency-three-state-optimization.md).

## What it finds

scikit-learn's linear discriminant of the shots, and its boundaries as rays from where they meet, as
tergite-tuner stores them:

| Fit | Stored as | Is |
| --- | --- | --- |
| `centroid_I`, `centroid_Q` | the same | Where the boundaries meet. |
| `omega_01`, `omega_12`, `omega_20` | the same | The angle, in degrees from 0 to 360, of the boundary between 0 and 1, 1 and 2, and 2 and 0, from the centroid. |
| `fidelity` | not stored | The mean share of each state's shots read as it. |

A shot is read as the state of the sector it falls in. These are the true boundaries; tergite-tuner's,
where each state's score is 0, are the same for as many shots of each state, as here. The device file
does not measure three states: qrace-control thresholds one line.

## How it fails

Shots read as their states half the time or less, where chance is a third, are `AnalysisFailed`. Fewer than
10 shots of each state, shots that are not finite or that do not spread over the IQ plane are `InvalidInput`
or `AnalysisFailed`.

## On the twin

On every test chip, each qubit's shots are told apart more than 80% of the time: 99% on `two_transmons`,
98% on `three_transmons`' q2 and q3, and 82% on its q1, which is read out at its dip in 2.
