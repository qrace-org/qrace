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
quantify executor gives on the simulated chip. Left of it:

- **As late as possible.** rfqontrol's `alap` refuses the placements its OpenQASM converter
  writes, so programs run as soon as possible, their measurements aligned by a barrier.
  rfqontrol is to schedule a program as late as possible, as qblox-scheduler does.
- **Readings that do not start together.** rfqontrol's twin keeps only a coupled group's
  populations between readings, so a qubit read while its entangled partner is still played
  loses the correlation: a Bell pair read a gate apart comes out uniform. The barrier hides
  it for a circuit's last measurements; the twin is to keep the state a reading leaves.
- **Readout inputs.** rfqontrol c7c7e48 reads a readout module with no input wired through
  its first input, as qblox-scheduler does. Pin it, and drop the executor's own links.
- **Published `defcal`s.** `add_pulse_calibration` publishes none yet; it is to publish the
  program's `defcal`s, as the quantify executor publishes its gates as samples.
- **Packaging.** `pkg/build.sh` is to build rfqontrol's wheel from the commit `uv.lock` pins,
  as `pkg/build-bragi.sh` builds bragi's, and the release to ship it; both CI pipelines then
  need Rust.
- **Tests.** The behaviours [docs/how_circuits_run.md](docs/how_circuits_run.md) lists, on
  both executors.

## 2. An rfqontrol-tuner calibrator

`BCC_CALIBRATOR=rfqontrol` recalibrates with rfqontrol-tuner, on the rfqontrol executor's
instruments or twin.

- It reads the files tergite-tuner does: the device config, the SPI config and the node
  config (`BCC_CALIBRATION_*_FILE`), and the seed's calibration.
- Its results become a `DeviceCalibration`, with each coupler's CZ and parking current.
- It needs rfqontrol-tuner to tune a real chip first, its prototype 15.
- Each release ships rfqontrol-tuner's wheel, as rfqontrol's; from a checkout, its extra
  installs it from git.

## 3. A real device on rfqontrol

Run a device's jobs and recalibrations with the rfqontrol executor and calibrator, beside a
run with quantify on the same day, and compare the counts and calibrations. Then decide
whether the quantify executor stays.

## Open questions

- **`set_phase`.** rfqontrol sets a frame's phase as OpenPulse says, which undoes the
  shifts before it. The quantify executor resets the NCO's phase, which also drops what the
  carrier has turned through since the shot began. Which does a pulse-level job mean?
- **Checks at upload.** Should the upload's checks call rfqontrol's parser, so that
  `openpulse` goes too? Then the API imports rfqontrol, and the core installs it.
- **Another language.** The rest of the backend is a web service that waits on SQL and the
  network, where Python costs little. A rewrite in Rust would make it one binary, with no
  Python to install, and linked to rfqontrol directly. It is worth it only if installing or
  running the Python service is what hurts once the steps above are done.
