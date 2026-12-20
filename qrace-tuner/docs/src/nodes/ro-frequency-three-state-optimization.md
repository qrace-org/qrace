# ro_frequency_three_state_optimization

Finds the readout frequency at which each resonator's responses to its qubit in 0, 1 and 2 lie furthest
apart. It runs after `resonator_spectroscopy_2`.

## What it measures

S21 over the readout frequency, with the qubit prepared in each state, as
[`ro_frequency_two_state_optimization`](ro-frequency-two-state-optimization.md): `x` for 1, `x` and `x_12`
for 2.

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `frequency_span` | The span of the sweep, in Hz, around the middle of `clock_freqs:readout` and `extended_clock_freqs:readout_2`. It is one chip's: how far apart its dips lie. tergite-tuner centres it on `VNA_frequency`. | None. tergite-tuner's chip took 6 MHz. |
| `frequency_points` | How many frequencies, from 3 to 1,000. | 91, tergite-tuner's. |
| `repetitions` | How many times the program runs, in the `all` section. | 1024, tergite-tuner's. |

## What it finds

`frequency`, stored as `extended_clock_freqs:readout_3state_opt`: where tergite-tuner's weighing of the
states' S21 is highest, `(|S0 - S1| + 2 |S1 - S2| + |S2 - S0|) / 4`, refined by a parabola through it and
its neighbours. `distance` is that weighing there. Values that are not finite, states that read the same
at every frequency, and a highest point at the sweep's end are `AnalysisFailed`.

## On the twin

On every test chip, each frequency lies between the dips in 0 and in 2. Where the dispersive shift is wider
than the resonator, the weighing can pick the dip in 2, where 0 and 1 read alike: it does on
`three_transmons`' q1.
