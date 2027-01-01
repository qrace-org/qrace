# rabi_oscillations_12

Finds each qubit's pi pulse from 1 to 2: the amplitude of a DRAG pulse of `r12:ef_duration` that turns it
from 1 to 2. It runs after `qubit_12_spectroscopy`, and reads out at `extended_clock_freqs:readout_1`.

## What it measures

S21 over the amplitude of the pulse on the transition from 1 to 2, after `x`:

```qasm
reset q[element];
x q[element];
drive_12(mw_amplitudes[element, point]) q[element];
measured[element * points + point] = measure q[element];
```

Its DRAG coefficient is `r12:ef_motzoi`, 0 until it is calibrated, as tergite-tuner's.

## Its settings

As [`rabi_oscillations`](rabi-oscillations.md)'s, but `amplitude_max` is 0.8, tergite-tuner's.
`r12.ef_duration` is a value of the device state; tergite-tuner's defaults to 20 ns, and its chip took
76 ns.

## What it finds

As `rabi_oscillations`: `amp180`, stored as `r12:ef_amp180`.

## How it fails

As [`rabi_oscillations`](rabi-oscillations.md#how-it-fails).

## On the twin

On every test chip, each pi amplitude is within 3% of the chip's: `1 / √2` of the pi amplitude from 0 to 1
of the same length, since the transition's matrix element is `√2` times as large.
