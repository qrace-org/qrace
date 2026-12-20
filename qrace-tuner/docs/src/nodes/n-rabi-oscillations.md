# n_rabi_oscillations

Finds each qubit's pi amplitude, `rxy:amp180`, finer than `rabi_oscillations` does. It runs after
`motzoi_parameter`, with its DRAG coefficient.

## What it measures

S21 after pairs of pulses, repeated, at amplitudes about `rxy:amp180`:

```qasm
reset q[element];
int repetition = 0;
while (repetition < int(X_repetitions[element, row])) {
    drive(mw_amplitudes[element, point]) q[element];
    drive(mw_amplitudes[element, point]) q[element];
    repetition += 1;
}
measured[...] = measure q[element];
```

At the pi amplitude each pair turns the qubit a whole turn; an error adds up with each pair. The first row
plays no pairs, and measures the ground state.

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `amplitude_span` | How far the sweep goes either side of `rxy:amp180`, as a part of it: above 0 and below 1, and within full scale. | 0.06: tergite-tuner's ±0.045 at its chip's 0.73. |
| `amplitude_points` | How many amplitudes, from 5 to 1000. | 30, tergite-tuner's. |
| `x_repetitions` | As `motzoi_parameter`'s. | 1, 7, 13 and 19, tergite-tuner's. |
| `repetitions` | How many times the program runs, in the `all` section. | 1024 |

tergite-tuner sweeps a fixed ±0.045; this sweeps a part of the amplitude, which holds for a chip whose pi
amplitude is another.

## What it finds

As `motzoi_parameter`: the amplitude at which the readouts are nearest the ground state.

| Fit | Is | Field |
| --- | --- | --- |
| `amp180` | The amplitude, with no error. | `rxy:amp180` |

## How it fails

As `motzoi_parameter`.

## On the twin

On each test chip, every qubit's pi amplitude is within 3% of the one the chip's Rabi rate gives.
