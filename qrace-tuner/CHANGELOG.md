# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions are
`{year}.{month}.{patch}`.

## [Unreleased]

### Added

- Datasets: variables over named axes, read and written as a `.npy` file for each with a `dataset.json`.
- Least squares as lmfit's `leastsq`, with bounds and each parameter's error, restarted until the
  chi-square stops falling.
- The analysis of `resonator_spectroscopy`: the hanger model fitted to each qubit's S21, and the dip's
  frequency. On tergite-tuner's recorded datasets it finds the frequencies tergite-tuner found. A fit that
  does not know the dip, such as one of a sweep with no dip, fails, and stores nothing.
- The documentation site, published per version.
- A session: it runs `resonator_spectroscopy` through rfqontrol on every qubit together, analyses what was
  measured, and stores each qubit's readout frequency, or marks it not calibrated.
- tergite-tuner's device and node configurations, checked before anything runs, the device state as
  tergite-tuner's `results.json`, and a run's folder.
- The device file: the device state as OpenPulse, which a node's program includes.
