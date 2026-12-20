# motzoi_parameter

Finds each qubit's DRAG coefficient, `rxy:motzoi`: the one at which a pi pulse turns the qubit without
turning its phase. It runs after `ramsey_correction`.

## What it measures

S21 after groups of four pi pulses, about x, -x, y and -y, repeated, at each coefficient:

```qasm
reset q[element];
int repetition = 0;
while (repetition < int(X_repetitions[element, row])) {
    rxy_motzoi(pi, 0, mw_motzois[element, point]) q[element];
    rxy_motzoi(pi, pi, mw_motzois[element, point]) q[element];
    rxy_motzoi(pi, pi / 2, mw_motzois[element, point]) q[element];
    rxy_motzoi(pi, 3 * pi / 2, mw_motzois[element, point]) q[element];
    repetition += 1;
}
measured[...] = measure q[element];
```

Each pair undoes the other but for the phase a wrong coefficient gives, which adds up with each group. The
first row plays no groups, and measures the ground state.

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `motzoi_min`, `motzoi_max` | The sweep's ends, each within 10. | -0.4 and 0.1, tergite-tuner's. |
| `motzoi_points` | How many coefficients, from 5 to 1000. | 40 |
| `x_repetitions` | How many groups each row plays: at least 2, each a whole number from 1 to 50, rising. A row of 0 is put before them. | 1, 7 and 13, tergite-tuner's. |
| `repetitions` | How many times the program runs, in the `all` section. | 1024 |

The coefficient a transmon needs is about `1 / (4π α σ)`, for an anharmonicity α in Hz and the pulse's
sigma, an eighth of `rxy:duration`: from -0.02 to -0.25 for a pulse of 20 to 100 ns, within the default
sweep.

## What it finds

At each coefficient, the distances of the readouts after each number of groups from the ground state's,
summed. The coefficient where they are least, refined by a parabola through it and its neighbours, is the
fit. tergite-tuner takes the coefficient where the readouts' magnitude, summed, is least, which holds only
where the ground state reads out smaller than the excited; where the readouts only agree with each other,
the groups have turned the qubit by whole turns between them.

| Fit | Is | Field |
| --- | --- | --- |
| `motzoi` | The coefficient, with no error. | `rxy:motzoi` |

## How it fails

`AnalysisFailed` when the readouts move by less than 3 times the noise over the sweep, are nowhere nearer
the ground state than half their furthest, or are nearest it at an end of the sweep.

## On the twin

On each test chip, every qubit's coefficient is within 10% of `1 / (4π α σ)`; they are within 4%.
