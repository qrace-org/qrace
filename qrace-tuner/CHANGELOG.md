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
  frequency. On tergite-tuner's recorded datasets it finds the frequencies tergite-tuner found.
- The documentation site, published per version.
