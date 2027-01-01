# ramsey_correction_12

Finds each qubit's frequency from 1 to 2 to a few kHz, from Ramsey fringes. It runs after
`rabi_oscillations_12`, and reads out at `extended_clock_freqs:readout_1`.

## What it measures

As [`ramsey_correction`](ramsey-correction.md), on the transition from 1 to 2, after `x`:

```qasm
reset q[element];
x q[element];
set_drive_frequency_12(ramsey_frequencies[element, frequency]) q[element];
x90_12 q[element];
delay[ramsey_delays[element, delay_index]] q[element];
x90_12 q[element];
measured[element * points + frequency * ramsey_delays_points + delay_index] = measure q[element];
```

tergite-tuner keeps the drive at `clock_freqs:f12` and turns the second pulse's phase by the detuning
times the delay; this drives at the detuned frequency, as `ramsey_correction` does. Its pulses are
`r12:ef_duration` long, where tergite-tuner's are `rxy:duration`: one pulse length for the transition.

## Its settings

As `ramsey_correction`'s, but its default `delays` are tergite-tuner's of the transition: 32, from 4 ns,
64 ns apart.

## What it finds

As `ramsey_correction`: the `frequency`, stored as `clock_freqs:f12`.

## How it fails

As [`ramsey_correction`](ramsey-correction.md#how-it-fails).

## On the twin

On every test chip, each frequency is within 20 kHz of the qubit's frequency plus its anharmonicity.
