# qubit_bring_up_spectroscopy

Finds each qubit's frequency when it is known only to within a few hundred MHz. It runs after
`resonator_spectroscopy`, and nothing runs after it: `qubit_01_spectroscopy` then finds the frequency
finer, around the one it found.

## What it measures

`qubit_01_spectroscopy`'s program, over a wide span of frequencies, with the amplitudes an outer sweep: the
program is compiled and run once for each amplitude, so that each run measures its frequencies only.

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `frequency_span` | The span of the sweep, in Hz, around `clock_freqs:f01`. | 500 MHz, tergite-tuner's. |
| `frequency_points` | How many frequencies, from 3 to 1000, as many as the instrument's program holds. | 701, tergite-tuner's. |
| `spec_amplitudes` | The amplitudes, each within full scale. They are one chip's, since its lines' attenuation sets them. | None: the node configuration gives them. tergite-tuner's are 0.008 and 0.08. |
| `repetitions` | How many times each run, in the `all` section. | 1024 |

`spec:spec_duration` is the spectroscopy pulse's length, as for `qubit_01_spectroscopy`.

## What it finds

As `qubit_01_spectroscopy`.

| Fit | Field |
| --- | --- |
| `frequency` | `clock_freqs:f01` |
| `amplitude` | `spec:spec_ampl_optimal` |

## How it fails

As `qubit_01_spectroscopy`.

## On the twin

On two test chips, each qubit's first guess put 40 to 120 MHz off, every frequency found is within 2 MHz
of the chip's: within the span of `qubit_01_spectroscopy` after it. Its steps are 0.7 MHz, and the strong
amplitude broadens the peak.
