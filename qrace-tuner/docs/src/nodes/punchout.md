# punchout

Finds each qubit's strongest readout that leaves its resonator dispersive: a readout too strong for the
transmon to shift the resonator moves its dip towards its bare frequency. It runs after nothing, and
nothing runs after it: it runs when it is the target, as in tergite-tuner, and stores the readout's
amplitude, which the nodes after it read out at.

## What it measures

S21 over the readout frequency at each amplitude. tergite-tuner sweeps the amplitude in its schedule;
qrace-control converts only `measure` as a measurement, so each amplitude is a run of its own, whose device file
reads out at it:

```qasm
for int point in [0:ro_frequencies_points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        set_readout_frequency(ro_frequencies[element, point]) q[element];
        measured[element * points + point] = measure q[element];
    }
}
```

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `ro_amplitudes` | The amplitudes: at least 2, rising, above 0 and within full scale. They are one chip's, since its lines' attenuation sets them. | None: the node configuration gives them. tergite-tuner's chip took 7 from 0.004 to 0.1. |
| `frequency_span` | The span of the sweep, in Hz, around `clock_freqs:readout`. It is one chip's. | None: the node configuration gives it. tergite-tuner's chip took 4 MHz. |
| `frequency_points` | How many frequencies, from 8 to 1000, as many as the instrument's program holds: about 900 on a QRM-RF. | 91, tergite-tuner's. |
| `repetitions` | How many times each run, in the `all` section. | 1024 |

## What it finds

The resonator's model is fitted at each amplitude, as `resonator_spectroscopy`'s; an amplitude it cannot be
fitted at is left out, as in tergite-tuner. The amplitude is the strongest before the first whose dip has
moved more than 0.4 of a linewidth from the weakest's, or the strongest swept if none has. tergite-tuner
compares each dip with the one before it, by 0.1 MHz, which is 0.4 of its chip's linewidth, so that what it
finds depends on the sweep's step.

| Fit | Is | Field |
| --- | --- | --- |
| `amplitude` | The amplitude, with no error. | `measure:pulse_amp` |
| `frequency` | The dip at that amplitude. | |
| `shift` | The furthest a dip moved, in linewidths. | |

## How it fails

`AnalysisFailed` when fewer than two amplitudes' resonators can be fitted.

## On the twin

On a test chip whose resonators punch out within full scale, each amplitude found is the strongest swept
whose dip the twin moves less than 0.4 of a linewidth.
