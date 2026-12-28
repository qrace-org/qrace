# ro_frequency_two_state_optimization

Finds the readout frequency at which the resonator's response to the qubit in state 0 and in state 1 lies
furthest apart. It runs after `resonator_spectroscopy_1`.

## What it measures

S21 over the readout frequency with the qubit in each state, prepared by nothing or by `x`:

```qasm
for int row in [0:qubit_states_points - 1] {
    for int point in [0:ro_opt_frequencies_points - 1] {
        for int element in [0:elements - 1] {
            reset q[element];
            if (qubit_states[element, row] > 0.5) {
                x q[element];
            }
            set_readout_frequency(ro_opt_frequencies[element, point]) q[element];
            measured[element * points + row * ro_opt_frequencies_points + point] = measure q[element];
        }
    }
}
```

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `frequency_span` | The span of the sweep, in Hz, around the middle of `clock_freqs:readout` and `extended_clock_freqs:readout_1`. It is one chip's. | None: the node configuration gives it. tergite-tuner's is 4 MHz around its `VNA_frequency`. |
| `frequency_points` | How many frequencies, from 3 to 1000. | 91, tergite-tuner's. |
| `repetitions` | How many times each point is measured, in the `all` section. | 1024 |

## What it finds

The distance between the two states' S21 at each frequency. The frequency is the furthest, refined by a
parabola through it and its neighbours; tergite-tuner takes the furthest point. Two dips less than a
linewidth apart lie furthest apart halfway between them, and dips further apart at either dip.

| Fit | Is | Field |
| --- | --- | --- |
| `frequency` | The frequency, with no error. | `extended_clock_freqs:readout_2state_opt` |
| `distance` | How far apart the states lie there. | |

## How it fails

`AnalysisFailed` when the states lie furthest apart at an end of the sweep.

## On the twin

On every test chip the frequency lies between the resonator's dips with the qubit in 0 and in 1. Their
dispersive shifts are a few linewidths, so it lies at one of the dips.
