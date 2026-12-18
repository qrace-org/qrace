# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions are
`{year}.{month}.{patch}`.

## [Unreleased]

### Added

- Design, roadmap and contribution guide.
- Documentation site in `docs/`, published once per version.
- `rfqontrol::qblox::Cluster`: connect to a Qblox cluster, upload a sequence, arm, start and stop a
  sequencer, read its status and fetch its acquisitions.
- `rfqontrol-emulator`: an emulated Qblox cluster that answers SCPI on a local port.
- `run_sequence` example.
- C ABI for the Qblox transport, `rfqontrol-ffi`, with its header `include/rfqontrol.h`.
- Python wrapper in `bindings/python`.
- Go wrapper in `bindings/go`.
- `rfqontrol-schedule`: the timed schedule, with pulses, clock phase and frequency changes, voltage
  offsets and acquisitions.
- `rfqontrol::qblox::HardwareConfig`: the hardware configuration, read from JSON or YAML.
- `Cluster` calls that set and read module parameters, sequencer configuration, channel maps and the
  scope configuration.
- `rfqontrol::qblox::compile`: compile a timed schedule into Q1ASM programs, waveforms, weights and
  settings that match `qblox-scheduler`'s.
- `rfqontrol::qblox::prepare`, `start` and `wait_done`: run compiled instructions on a cluster.
- `Cluster` calls that start and stop all sequencers, clear acquired data and store a recorded trace.
- `rfqontrol::schedule`: the timed schedule, re-exported.
