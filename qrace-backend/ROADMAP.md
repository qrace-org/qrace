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
MSS's protocol import neither, and stay as they are.

Both executors are kept until the rfqontrol one has run a real device: a device chooses its
own with `BCC_EXECUTOR_TYPE`.

## 1. A calibrator interface beside the executor's

A calibrator is chosen by `BCC_CALIBRATOR`, as the executor is by `BCC_EXECUTOR_TYPE`, but
its interface lives in the quantify executor
(`libs/quantum_executor/quantify/calibrators/`). It takes quantify's instruments
(`CalibrationHardware`), and it chooses the classes of the quantify device's elements.

- Move `Calibrator`, `CalibrationFiles` and `get_calibrator` to
  `libs/quantum_executor/base/calibrator.py`, free of any control stack.
- Each executor gives the hardware its calibrators run on: the quantify executor its
  `CalibrationHardware`, the rfqontrol executor its own.
- Each calibrator says which executors it runs on: `tuner` and `bragi` on `quantify`,
  `rfqontrol` on `rfqontrol`. A device that pairs a calibrator with another executor refuses
  to start, naming both, as one whose calibrator is not installed does now.
- The element classes stay the quantify executor's affair: it asks its calibrator for them.

## 2. An extra for each part, with only what it needs

The core backend installs no control stack, and no extra installs another's. A device
installs the extras of its executor, its calibrator and, if simulated, its chip:

| Extra | Installs | Is for |
| --- | --- | --- |
| `quantify` | qblox-scheduler, qblox-instruments, and networkx at the version they need | `BCC_EXECUTOR_TYPE=quantify` |
| `quantify-twin` | tergite-twin and threadpoolctl | a `[simulator.chip]` on the quantify executor |
| `tuner` | tergite-tuner | `BCC_CALIBRATOR=tuner` |
| `bragi` | bragi-quantum | `BCC_CALIBRATOR=bragi` |
| `rfqontrol` | rfqontrol | `BCC_EXECUTOR_TYPE=rfqontrol` |
| `rfqontrol-twin` | rfqontrol-twin | a `[simulator.chip]` on the rfqontrol executor |
| `rfqontrol-tuner` | rfqontrol-tuner | `BCC_CALIBRATOR=rfqontrol` |

So a real device on quantify recalibrated by tergite-tuner installs
`--extra quantify --extra tuner`, and a simulated one on rfqontrol
`--extra rfqontrol --extra rfqontrol-twin --extra rfqontrol-tuner`: a real device installs no
twin, and an rfqontrol device nothing of qblox-scheduler's.

- Keep in the core what parses and checks a job at upload (`openpulse`), and what keeps its
  results (`numpy`, `h5py`, `xarray`), as the API needs them whatever the executor.
- Move what the core imports from qblox-scheduler out of it: `base/executor.py` and
  `utils/logger.py` import it now.
- A device whose executor, calibrator or chip is not installed refuses to start, naming the
  extra; so does one that pairs a calibrator with an executor it does not run on.
- The API never imports an executor, so it starts without any.
- `pkg/build.sh` exports every extra, so the installers hold both stacks.

## 3. An rfqontrol executor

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
- **Tests.** The behaviours [docs/how_circuits_run.md](docs/how_circuits_run.md) lists are
  tested on both executors: the same circuits, schedules and counts on the simulated chip.

## 4. An rfqontrol-tuner calibrator

`BCC_CALIBRATOR=rfqontrol` recalibrates with rfqontrol-tuner, on the rfqontrol executor's
instruments or twin.

- It reads the files tergite-tuner does: the device config, the SPI config and the node
  config (`BCC_CALIBRATION_*_FILE`), and the seed's calibration.
- Its results become a `DeviceCalibration`, with each coupler's CZ and parking current.
- It needs rfqontrol-tuner to tune a real chip first, its prototype 15.

## 5. A real device on rfqontrol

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
