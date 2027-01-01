# motzoi_12_parameter

Finds the DRAG coefficient of each qubit's pulse from 1 to 2. It runs after `ramsey_correction_12`, and
reads out at `extended_clock_freqs:readout_1`.

## What it measures

As [`motzoi_parameter`](motzoi-parameter.md), from 1: after `x`, pairs of pi pulses from 1 to 2 about x and
against it, as tergite-tuner's, with the coefficient swept. Row 0 plays no pairs: state 1, which the others
are measured against.

```qasm
x q[element];
int repetition = 0;
while (repetition < int(X_repetitions[element, row])) {
    rxy_motzoi_12(pi, 0, mw_motzois[element, point]) q[element];
    rxy_motzoi_12(pi, pi, mw_motzois[element, point]) q[element];
    repetition += 1;
}
```

Its pulses are `r12:ef_duration` long, where tergite-tuner's are `rxy:duration`.

## Its settings

As `motzoi_parameter`'s, with tergite-tuner's defaults of the transition: 41 coefficients from -0.2 to
0.4, and `x_repetitions` 1, 5 and 9.

## What it finds

As `motzoi_parameter`: the coefficient whose rows lie nearest state 1, stored as `r12:ef_motzoi`.

## How it fails

As [`motzoi_parameter`](motzoi-parameter.md#how-it-fails).

## On the twin

A pulse from 1 to 2 also drives the transition from 0 to 1, `α` away with half its matrix element squared,
so its coefficient is `-1 / (16π α σ)`: a quarter of the one from 0 to 1, and of the other sign. On every test
chip each is within 0.006 of it. Its pull is weak: on `three_transmons`, whose noise is the highest, that
takes 400 repetitions and `x_repetitions` of 1, 9 and 17.
