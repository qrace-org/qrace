# rabi_oscillations

Finds each qubit's pi pulse: the amplitude of a DRAG pulse that turns it from 0 to 1. It runs after
`qubit_01_spectroscopy`, so that the drive is at the qubit's frequency.

## What it measures

S21 at the readout frequency, over the amplitude of a DRAG pulse of `rxy:duration`:

```qasm
for int point in [0:points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        drive(mw_amplitudes[element, point]) q[element];
        measured[element * points + point] = measure q[element];
    }
}
```

The pulse's sigma is a quarter of its length, as qblox-scheduler's, and its DRAG coefficient is
`rxy:motzoi`, 0 until it is calibrated.

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `amplitude_max` | The last amplitude; the first is 0.002. | 0.9, tergite-tuner's: near the instrument's full scale, so it holds for any chip whose pi pulse the instrument can give. |
| `amplitude_points` | How many amplitudes, from 5 to 1,000. | 61, tergite-tuner's. |
| `repetitions` | How many times the program runs, in the `all` section. | 1024, tergite-tuner's. |
| `rxy.duration` | The pulse's length, a value of the device state. | None. tergite-tuner's chip took 28 ns. |

## What it finds

The readout is projected on the line in the IQ plane that it spreads most along, from the first point. A
cosine, `offset - amplitude * cos(2π * frequency * x)`, is fitted to it: at its least with no drive, as
tergite-tuner's `RabiModel`.

| Fit | Is | Field |
| --- | --- | --- |
| `amp180` | Half the period, `1 / (2 * frequency)`, with its error. | `rxy:amp180` |

## How it fails

`AnalysisFailed` when the fit cannot give the frequency's error or knows it to more than 5%, the cosine
swings less than 3 times the noise, or the pi amplitude is outside the sweep. tergite-tuner fails only the
last, past 0.95.

## On the twin

On each test chip, `amp180` is within 3% of the amplitude whose pulse's area turns the qubit half a turn,
and within 2% on most: a pulse of tens of nanoseconds does not turn a transmon, which has a third level,
exactly as its area says.
