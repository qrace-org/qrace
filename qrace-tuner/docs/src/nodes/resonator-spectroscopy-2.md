# resonator_spectroscopy_2

Finds each resonator's frequency with its qubit in 2. It runs after `motzoi_12_parameter`.

## What it measures

As [`resonator_spectroscopy_1`](resonator-spectroscopy-1.md), after `x` and `x_12`.

## Its settings

As `resonator_spectroscopy_1`'s, but the sweep is centred where the dip in 2 is expected: as far from the
dip in 1 as that is from the dip in 0. tergite-tuner centres it on the resonator's `VNA_frequency`.

## What it finds

As `resonator_spectroscopy`: `frequency`, stored as `extended_clock_freqs:readout_2`, `Ql` as `Ql_2`
and `minimum` as `resonator_minimum_2`. tergite-tuner stores the frequency alone.

## How it fails

As [`resonator_spectroscopy`](resonator-spectroscopy.md#how-it-fails).

## On the twin

On every test chip, each frequency is within 5% of a linewidth of the twin's dip in 2, twice the
dispersive shift from the dip in 0.
