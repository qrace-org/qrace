# qubit_12_spectroscopy

Finds each qubit's frequency from 1 to 2. It runs after `resonator_spectroscopy_1`, and reads out at
`extended_clock_freqs:readout_1`, the resonator's frequency with the qubit in 1, as tergite-tuner's.

## What it measures

S21 over the frequency of a square pulse on the transition from 1 to 2, after `x`:

```qasm
reset q[element];
x q[element];
set_drive_frequency_12(spec_frequencies[element, frequency]) q[element];
spectroscopy_12(spec_amplitudes[element, amplitude]) q[element];
measured[element * points + amplitude * spec_frequencies_points + frequency] = measure q[element];
```

## Its settings

As [`qubit_01_spectroscopy`](qubit-01-spectroscopy.md)'s, around `clock_freqs:f12`: the device
configuration's `VNA_f12_frequency` until a run finds it. `frequency_span` and `spec_amplitudes` are one
chip's; tergite-tuner's chip took 6 MHz, and amplitudes from 0.006 to 0.03.

## What it finds

As `qubit_01_spectroscopy`: the clearest peak's `frequency`, stored as `clock_freqs:f12`, and its
`amplitude`, as `spec:spec_ampl_12_optimal`. tergite-tuner takes the highest point of |S21| and does not
judge it.

## How it fails

As [`qubit_01_spectroscopy`](qubit-01-spectroscopy.md#how-it-fails).

## On the twin

On every test chip, each frequency is within 20 kHz of the qubit's frequency plus its anharmonicity once
`ramsey_correction_12` has run.
