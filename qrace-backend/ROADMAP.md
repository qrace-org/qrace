# Tergite Backend — Roadmap

What is planned, in the order it is to be done. The commit that finishes an item deletes it
here; one that finds a gap adds it. How the backend works today is in [DESIGN.md](DESIGN.md).

## Goal: a backend without qblox-scheduler

The backend is to run its devices with rfqontrol, a Rust library with Python bindings. It
compiles OpenQASM 3, OpenPulse included, to Qblox clusters, drives the clusters and SPI racks
itself, and has a twin of a chip. Its tuner, rfqontrol-tuner, recalibrates the device.
Together they replace qblox-scheduler, qblox-instruments, tergite-twin and tergite-tuner, and
their dependencies.

Measured on qblox-scheduler 1.1.1's own fixtures, on one Mac:

| | qblox-scheduler | rfqontrol |
| --- | --- | --- |
| Compiling a schedule, warm | 2.8–4.5 ms | 0.07–0.15 ms |
| Importing it | 0.85–0.93 s | under 10 ms |
| A process's peak memory, one compile | 253 MB | 4 MB |
| Installed | 132 packages, about 590 MB | one 5 MB library |

A job's shots take far longer on the instruments than either compiles, so jobs run about as
long. What changes is the heavy worker's memory and start-up, the size of an installation,
and the pins that qblox-scheduler holds the backend to (`networkx`, the `pyqt5` override).

Only the executor and the calibrators change. The API, the workers, the SQL database and
MSS's protocol import neither, and stay as they are. The core installs no control stack: the
quantify executor is the `quantify` extra, which `tuner` and `bragi` install too, and every
calibrator implements `base/calibrator.py`'s `Calibrator` on its executor's hardware.

Both executors are kept until the rfqontrol one has run a real device: a device chooses its
own with `BCC_EXECUTOR_TYPE`.

## 1. An rfqontrol executor

`RfqontrolExecutor`, in `libs/quantum_executor/rfqontrol/`, as
[docs/executors.md](docs/executors.md#adding-an-executor) says to add one.

- **Configuration.** rfqontrol reads qblox-scheduler's hardware compilation config and
  `QuantumDevice` files, so a device's `quantify-config.json` serves both. The device's
  calibration is written as a `QuantumDevice` file for rfqontrol to compile against, in place
  of `quantify/device.py`'s objects.
- **Compiling.** Each circuit's OpenQASM goes to rfqontrol whole, `cal` and `defcal` blocks
  included. What the backend does to a circuit stays the backend's: the checks at upload, the
  pulse limits, the phase directions, the qubits' numbering and the readout channels. rfqontrol
  times the gates itself, as `quantify/scheduling.py` does now.
- **Running.** rfqontrol's driver plays the programs on the clusters, and its IQ points are
  saved as the quantify executor's are, so postprocessing does not change.
- **Estimates and defcals.** A job's duration, for the booking rules, comes from rfqontrol's
  compiled schedule; the published `defcal`s from the gates it compiles.
- **The simulated chip.** `[simulator.chip]` gives an rfqontrol-twin chip in place of a
  tergite-twin one, which plays the programs rfqontrol compiles as a cluster would.
- **Its extra.** `rfqontrol` installs rfqontrol, rfqontrol-tuner and rfqontrol-twin, and
  nothing of the `quantify` extra's; `pkg/build.sh` exports it beside the others.
- **Tests.** The behaviours [docs/how_circuits_run.md](docs/how_circuits_run.md) lists are
  tested on both executors: the same circuits, schedules and counts on the simulated chip.

## 2. An rfqontrol-tuner calibrator

`BCC_CALIBRATOR=rfqontrol` recalibrates with rfqontrol-tuner, on the rfqontrol executor's
instruments or twin.

- It reads the files tergite-tuner does: the device config, the SPI config and the node
  config (`BCC_CALIBRATION_*_FILE`), and the seed's calibration.
- Its results become a `DeviceCalibration`, with each coupler's CZ and parking current.
- It needs rfqontrol-tuner to tune a real chip first, its prototype 15.

## 3. A real device on rfqontrol

Run a device's jobs and recalibrations with the rfqontrol executor and calibrator, beside a
run with quantify on the same day, and compare the counts and calibrations. Then decide
whether the quantify executor stays.

## Open questions

- **Packaging.** rfqontrol and rfqontrol-tuner are not on PyPI. Ship their wheels with each
  release, as bragi-quantum's are, or publish them.
- **Checks at upload.** Should the upload's checks call rfqontrol's parser, so that
  `openpulse` goes too? Then the API imports rfqontrol, and the core installs it.
- **Another language.** The rest of the backend is a web service that waits on SQL and the
  network, where Python costs little. A rewrite in Rust would make it one binary, with no
  Python to install, and linked to rfqontrol directly. It is worth it only if installing or
  running the Python service is what hurts once the steps above are done.
