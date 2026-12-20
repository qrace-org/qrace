# ro_amplitude_two_state_optimization

Finds the readout amplitude whose single shots tell state 0 from state 1 best, and the rotation and
threshold that read a shot as a bit. It runs after `ro_frequency_two_state_optimization`, at its frequency.

## What it measures

Single shots of each state at each amplitude: each amplitude is a run of its own, whose device file reads
out at it, as `punchout`'s. The dataset keeps every shot, over an axis `shots<qubit>` after the sweeps'.

```qasm
for int row in [0:qubit_states_points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        if (qubit_states[element, row] > 0.5) {
            x q[element];
        }
        set_readout_frequency(ro_frequencies[element, 0]) q[element];
        measured[element * points + row] = measure q[element];
    }
}
```

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `amplitude_lowest`, `amplitude_highest` | The sweep's ends, as fractions of `measure:pulse_amp`. | 0.25 and 1.2, tergite-tuner's. |
| `amplitude_points` | How many amplitudes, from 1 to 1000. | 45, tergite-tuner's. |
| `repetitions` | How many shots of each state at each amplitude, in the `all` section. | 1000, tergite-tuner's. |

## What it finds

At each amplitude, the linear discriminant of the two states' shots, as scikit-learn's
`LinearDiscriminantAnalysis` (see [Fitting](../reference/fitting.md#discriminant-analysis)), and its
assignment fidelity: the mean share of each state's shots read as it. The amplitude is the lowest of the
highest fidelity, as tergite-tuner's: where it has stopped rising.

Its discriminant reads a shot `(I, Q)` as 1 where `lda_coef_0 * I + lda_coef_1 * Q + lda_intercept` is
above 0. The rotation turns the discriminant's normal onto I, so that a shot turned by it is 1 above the
threshold, as a thresholded acquisition reads it.

| Fit | Is | Field |
| --- | --- | --- |
| `pulse_amp` | The amplitude. | `measure_2state_opt:pulse_amp` |
| `acq_rotation` | The rotation, from 0° to 360°. | `measure_2state_opt:acq_rotation` |
| `acq_threshold` | The threshold, in the units of I and Q. | `measure_2state_opt:acq_threshold` |
| `lda_coef_0`, `lda_coef_1`, `lda_intercept` | The discriminant. | the same names |
| `fidelity` | Its assignment fidelity. | |

None has an error.

Once a qubit has all four `measure_2state_opt` and `readout_2state_opt` values, the caller's device file
measures it as a bit; with only some of them, it measures I and Q, as before the node ran. See [the device file](../reference/session.md#the-device-file).

## How it fails

`AnalysisFailed` when the shots of an amplitude do not spread over the IQ plane, as when the two states
read the same.

## On the twin

On every test chip the fidelity is above 0.95: 0.975 on `three_transmons`, whose noise misreads up to 3%
of shots, and above 0.99 on the others. A caller's program that prepares 0 and 1 reads them back
as bits: on `two_transmons`, a prepared 0 is read as 1 in under 0.5% of shots, a prepared 1 as 1 in over
99%.
