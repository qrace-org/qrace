# ramsey_correction

Corrects each qubit's frequency from 0 to 1, to a few kHz: the frequency at which Ramsey fringes vanish. It
runs after `rabi_oscillations`, whose pi pulse it halves.

## What it measures

S21 at the readout frequency, over the drive's frequency and the delay between two half pi pulses:

```qasm
for int frequency in [0:ramsey_frequencies_points - 1] {
    for int delay_index in [0:ramsey_delays_points - 1] {
        for int element in [0:elements - 1] {
            reset q[element];
            set_drive_frequency(ramsey_frequencies[element, frequency]) q[element];
            x90 q[element];
            delay[ramsey_delays[element, delay_index]] q[element];
            x90 q[element];
            measured[element * points + frequency * ramsey_delays_points + delay_index] = measure q[element];
        }
    }
}
```

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `detunings` | The drive's detunings from the qubit's `clock_freqs:f01`, in Hz, rising; at least 3. | tergite-tuner's six, from −2.1 to 1.9 MHz, which hold for a qubit its spectroscopy found. |
| `delays` | The delays, in seconds, from 0, rising; at least 10. | tergite-tuner's 22, from 4 ns every 96 ns. |
| `repetitions` | How many times the program runs, in the `all` section. | 1024, tergite-tuner's. |

The dataset's axes are the drive's frequencies, `ramsey_frequencies<qubit>`, rather than tergite-tuner's
detunings, so that it is analysed with no device state; and `ramsey_delays<qubit>`.

## What it finds

At each drive frequency, a decaying cosine is fitted to the projected readout over the delay; its
frequency is the drive's distance from the qubit. Where the fringes do not decay over the delays, as for a
qubit whose T2 is tens of microseconds, the fit takes their time to no end and cannot give errors, so a
cosine is fitted instead. Those distances fall on a V whose slopes are 1 and whose
point is the qubit's frequency, which is fitted, weighting each distance by its error.

| Fit | Is | Field |
| --- | --- | --- |
| `frequency` | The qubit's frequency, with its error. | `clock_freqs:f01` |

tergite-tuner signs each distance by which side of the V it is on, fits a line of any slope through them,
and takes where it crosses 0. The slope is 1 by its physics, so this node fits one value, not two.

tergite-tuner keeps the drive at the qubit's frequency and turns the second pulse's phase by the detuning
times the delay. This node sets the drive's frequency instead, which turns its frame by as much during the
delay: the fringes are the same, and the program needs no phase worked out for each point.

## How it fails

`AnalysisFailed` when fewer than 3 drive frequencies' fringes are fitted, the V puts the qubit outside the
drive frequencies, or its error is more than a tenth of the smallest step between them.

## On the twin

On each test chip it finds each qubit within 20 kHz of its frequency, from a spectroscopy within 100 kHz.
