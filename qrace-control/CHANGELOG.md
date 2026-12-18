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
