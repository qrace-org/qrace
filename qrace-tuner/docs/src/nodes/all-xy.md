# all_xy

Measures how far each qubit's gates are from right. It runs after `n_rabi_oscillations`, and changes
nothing it uses.

## What it measures

S21 after each of 21 pairs of turns about x and y, by pi and pi-half, as tergite-tuner's, then after
nothing and after `x`, the ground and the excited state:

```qasm
reset q[element];
switch (int(XY_pairs[element, point])) {
    case 0 { }
    case 1 { rxy(pi, 0) q[element]; rxy(pi, 0) q[element]; }
    ...
    case 21 { }
    case 22 { x q[element]; }
}
measured[element * points + point] = measure q[element];
```

Five pairs leave the qubit in its ground state, twelve on the equator and four in its excited state. A
wrong amplitude, DRAG coefficient or frequency moves a different set of them.

tergite-tuner plays a turn by 0, an identity, as a pulse of no amplitude; here it is left out, so a pair
with one is a pulse shorter. A pulse of no amplitude turns nothing, and the delay it adds is a few
nanoseconds of decay.

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `repetitions` | How many times the program runs, in the `all` section. | 1024 |

## What it finds

Each readout's place on the line from the ground state's to the excited state's is the excited state's
population. Its distance from what the pair should give, averaged over the pairs, is the fit; its error is
their spread, as tergite-tuner's.

| Fit | Is | Field |
| --- | --- | --- |
| `all_xy_error` | The mean distance, from 0 to 1. | `all_xy_error` |

## How it fails

`AnalysisFailed` when the ground and the excited state read out the same. A large error is a measurement,
not a failure.

## On the twin

On each test chip, every qubit's error is under 0.06 at 200 repetitions; it is from 0.015 to 0.04, about
the noise.
