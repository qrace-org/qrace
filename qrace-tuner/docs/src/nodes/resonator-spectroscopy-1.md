# resonator_spectroscopy_1

Finds each resonator's frequency with its qubit in state 1, so that a readout can tell the two states
apart. It runs after `n_rabi_oscillations`, so that its pi pulse is calibrated.

## What it measures

S21 over the readout frequency after a pi pulse:

```qasm
for int point in [0:points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        x q[element];
        set_readout_frequency(ro_frequencies[element, point]) q[element];
        measured[element * points + point] = measure q[element];
    }
}
```

tergite-tuner reads out on a second clock, `ro1`; this sets the readout frequency of the one clock, as
`resonator_spectroscopy` does.

## Its settings

As `resonator_spectroscopy`'s, around `clock_freqs:readout`, the resonator's frequency with the qubit in
state 0. The span must hold the dispersive shift. `reset:duration` must let the excited state decay before
the next point: tergite-tuner's node configuration takes 240 µs.

## What it finds

As `resonator_spectroscopy`.

| Fit | Field |
| --- | --- |
| `frequency` | `extended_clock_freqs:readout_1` |
| `Ql` | `Ql_1`, and its error in `Ql_1_error` |
| `minimum` | `resonator_minimum_1` |

## How it fails

As `resonator_spectroscopy`.

## On the twin

On each test chip, every resonator's frequency with its qubit excited is within 5% of a linewidth of the
chip's frequency plus its dispersive shift.
