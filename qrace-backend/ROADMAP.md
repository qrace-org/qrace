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

## 1. What is left of the rfqontrol executor

`RfqontrolExecutor` runs gate-level and pulse-level jobs, on clusters or on rfqontrol's twin,
as [docs/executors.md](docs/executors.md#the-rfqontrol-executor) says, with the counts the
quantify executor gives on the simulated chip, timed as late as possible as the quantify
executor's, and tested against [docs/how_circuits_run.md](docs/how_circuits_run.md). Left of it:

- **Real hardware.** Its runs on clusters are checked against an emulator only; section 3
  runs it on a device.

## 2. What is left of the rfqontrol-tuner calibrator

`BCC_CALIBRATOR=rfqontrol-tuner` recalibrates the simulated chip on the rfqontrol executor's
twin, as [docs/configuration.md](docs/configuration.md#calibrators) says. Left of it:

- **A real chip.** rfqontrol-tuner has tuned twins only: its prototype 15.
- **Wheels.** Each release ships rfqontrol-tuner's wheel, as rfqontrol's; until then, its
  extra installs it from git, with Rust.
- **Currents at start-up.** The twin's rack starts at 0 A; a coupler parked elsewhere is
  parked again only by the next recalibration. A real rack keeps its currents.

## 3. A real device on rfqontrol

Run a device's jobs and recalibrations with the rfqontrol executor and calibrator, beside a
run with quantify on the same day, and compare the counts and calibrations. Then decide
whether the quantify executor stays.

## Open questions

- **Checks at upload.** Should the upload's checks call rfqontrol's parser, so that
  `openpulse` goes too? Then the API imports rfqontrol, and the core installs it.
- **Another language.** The rest of the backend is a web service that waits on SQL and the
  network, where Python costs little. A rewrite in Rust would make it one binary, with no
  Python to install, and linked to rfqontrol directly. It is worth it only if installing or
  running the Python service is what hurts once the steps above are done.
