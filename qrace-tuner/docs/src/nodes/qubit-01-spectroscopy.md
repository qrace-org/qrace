# qubit_01_spectroscopy

Finds each qubit's frequency from 0 to 1: the peak in its readout as a drive tone is swept over it. It runs
after `resonator_spectroscopy`, so that the readout is at the resonator's dip.

## What it measures

S21 at the readout frequency, over the drive's amplitude and frequency: for each point and each qubit, the
qubit is reset, driven by a tone of `spec:spec_duration`, and measured.

```qasm
for int amplitude in [0:spec_amplitudes_points - 1] {
    for int frequency in [0:spec_frequencies_points - 1] {
        for int element in [0:elements - 1] {
            reset q[element];
            set_drive_frequency(spec_frequencies[element, frequency]) q[element];
            spectroscopy(spec_amplitudes[element, amplitude]) q[element];
            measured[element * points + amplitude * spec_frequencies_points + frequency] = measure q[element];
        }
    }
}
```

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `frequency_span` | The span of the sweep, in Hz, around the qubit's `clock_freqs:f01`: its `VNA_f01_frequency` until a run finds it. It is one chip's: how well the qubit's frequency is known. | None. tergite-tuner's chip took 6 MHz. |
| `frequency_points` | How many frequencies, from 3 to 1,000. | 71, tergite-tuner's. |
| `spec_amplitudes` | The tone's amplitudes. They are one chip's: how strongly its qubits are driven. | None. tergite-tuner's chip took 5 from 0.001 to 0.008. |
| `spec.spec_duration` | The tone's length, a value of the device state. | None. tergite-tuner's chip took 3 µs. |
| `repetitions` | How many times the program runs, in the `all` section. | 1024, tergite-tuner's. |

The dataset has the axes `spec_amplitudes<qubit>` and `spec_frequencies<qubit>`, and a variable
`y<qubit>` over them.

## What it finds

For each amplitude, each point's distance in the IQ plane from the sweep's median, and the noise as the
median absolute deviation of those distances. The peak is the point furthest from the rest, and its height
how many times the noise it stands above the median. The clearest peak over the amplitudes gives:

| Fit | Is | Field |
| --- | --- | --- |
| `frequency` | The top of a parabola through the peak and its two neighbours. | `clock_freqs:f01` |
| `amplitude` | The tone's amplitude the peak is at. | `spec:spec_ampl_optimal` |

tergite-tuner takes the largest `|S21|`, which finds a peak only where the readout rises with the qubit in
1; a distance finds a dip too.

## How it fails

- `InvalidInput`, before anything runs, for a setting missing or out of its range.
- `AnalysisFailed` when the clearest peak is less than 6 times the noise, so there is no transition in the
  sweep, or does not fall to half its height on both sides within the sweep, so the transition may be
  outside it.
