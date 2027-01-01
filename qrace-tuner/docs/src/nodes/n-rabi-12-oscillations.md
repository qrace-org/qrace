# n_rabi_12_oscillations

Finds each qubit's pi amplitude from 1 to 2 to a fraction of a percent. It runs after
`motzoi_12_parameter`, and reads out at `extended_clock_freqs:readout_1`. Nothing runs after it, as in
tergite-tuner.

## What it measures

As [`n_rabi_oscillations`](n-rabi-oscillations.md), from 1: after `x`, pairs of pulses from 1 to 2 at
amplitudes around `r12:ef_amp180`.

## Its settings

As `n_rabi_oscillations`'s, with tergite-tuner's 31 amplitudes and `x_repetitions` of 1, 5 and 9.
`amplitude_span` is 0.06 of `r12:ef_amp180`, as there; tergite-tuner sweeps ±0.05 of full scale.

## What it finds

As `n_rabi_oscillations`: `amp180`, stored as `r12:ef_amp180`.

## How it fails

As [`motzoi_parameter`](motzoi-parameter.md#how-it-fails).

## On the twin

On every test chip, each pi amplitude is within 3% of the chip's.
