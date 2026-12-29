# Change Log

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](http://keepachangelog.com/)
and this project follows versions of format `{year}.{month}.{patch_number}`.

## [Unreleased]

### Added

- Added `qrace-backend provision`, which creates an instance as a service, or with `--folder` one of your own without
  root
- Added a Python wheel, `qrace-backend`, which installs the program for anyone, with `pip` and without root
- Added `qrace-backend completions` and `manual`, which write a shell's completions and the pages of the manual; the
  packages install both
- Added recalibration recipes, `[recalibration.recipes.<name>]` in `backend_config.toml`: named
  lists of calibrator nodes that run by hand or on a schedule
- Added `GET /recalibration/recipes`, `POST /recalibration/recipes/{name}/run`,
  `GET /recalibration/runs` and `POST /recalibration/runs/{id}/cancel`, for MSS's admins to run
  recipes and to cancel a recalibration, one under way included
- Added database revision `0012`: a recalibration's `recipe` and `is_cancel_requested`
- Added `AGENTS.md`, and the layout rules to `CONTRIBUTING.md`
- Added `docs/rewrite_gains_and_costs.md`, what rewriting the backend in Rust gained and cost, with the figures
  measured
- Added a performance suite, `crates/backend/tests/performance.rs`, run by hand: it measures start,
  memory, endpoint latency and throughput, and jobs' time to a result, and fails on any measure
  more than a tenth worse than a baseline of the same machine
- Added `dev/compare_performance.sh`, which measures this checkout and another commit in turn with
  that suite
- Added a CI job to GitLab, `performance`, started by hand, which compares a branch's speed and
  memory with those of the commit it left `main` at
- Added readable-code rules to `CONTRIBUTING.md`
- Added registered clients: programs whose public keys an admin lists in `QRACE_BACKEND_CLIENTS_FILE` can submit jobs and read
  their results without MSS. None is taken by default. See `docs/auth.md`
- Added `GET /devices`, which gives a registered client the names of the devices that take it

### Changed

- Changed `/recalibration/init` and `/recalibration/cancel` to touch only the full
  recalibration's schedule, not recipes', and `/recalibration/info` to show only it
- Changed a recalibration's status, `RecalibrationStatus`, to take `cancelled`
- Changed `--workers` and `serve --reload`, which had no effect, to be refused, and the program that creates an instance
  to be `qrace-backend provision`
- Moved `docs/rust/parity.md` to `docs/python_parity.md`
- Moved the example configs into `examples/`, `.env.example` to `examples/env.example`,
  `DESIGN.md` and `ROADMAP.md` to `docs/design.md` and `docs/roadmap.md`, and `renovate.json`
  into `.github/`; the packages install the examples where they did
- Moved the libraries' crates into `crates/libs/`, `qrace-backend-device` as `qrace-backend-circuits`
- Merged `qrace-backend-api` into `qrace-backend`, the interface: `qrace_backend::http` serves the API, `qrace_backend::cli` runs the
  commands; the OpenAPI schema moved from `dev/openapi/` to `crates/backend/openapi/`
- Moved the JSON and value checks into `crates/libs/validation`, and the job file into the jobs
  service, `crates/services/jobs`
- Declared each route file's routes as a table of method, path and handler, which the router
  matches in the Python backend's order
- Gave each part of the business its service in `crates/services/`, owning its tables: `access`
  (users, MSS's signatures, job tokens), `bookings`, `devices` (parameters, switch), `jobs`
  (store, queue, MSS updates) and `recalibration`; `qrace-backend-db` keeps the connection, statements,
  migrations and locks, and the events kept for MSS moved to `qrace-backend-mss`
- Moved the supervisor of `qrace-backend start`, and what tells systemd a process is alive, into
  `crates/libs/supervisor`
- Split `qrace-backend-scheduler` by what each part is about: the loop, wake-ups and time limits stay in
  `crates/libs/scheduler`, behind a `Work` trait; the job stages and their upkeep go to the
  jobs service, running a recalibration to the recalibration service, what a worker runs a
  device with to the devices service, and the dispatcher that composes them to `qrace-backend worker`
- Moved the rules behind the routes into the services: booking and cancelling a booking, and
  submitting, cancelling and deleting a job, and a deleted user's jobs
- Redrew the code map in `docs/design.md` as interface, services and libs, with the way a job
  upload travels through them

### Fixed

- Fixed the frequency of a recalibrated CZ whose coupler has another `cz_mixer_frequency` than 4.4 GHz, or none: it was
  worked out as if it were 4.4 GHz
- Fixed two uploads of one job id at the same moment: the one that was refused could leave its circuits to be run as
  the other's job
- Fixed a wait for a cluster or an SPI rack that never timed out in a process sent signals over and over, as one that is
  profiled
- Fixed an SPI rack's serial port that stayed in use on Linux after a recalibration if another program had it open too

## [2027.02.0-rc.0] - 2026-12-23

### Changed

- The backend is now written in Rust, one `qrace-backend` binary with qrace-control and qrace-tuner built in. The REST API,
  MSS events, settings, config files, database, result files, package names and paths are as before, so an
  installed instance upgrades in place.
- It is faster and smaller. Serving two devices, it starts in 0.05 s instead of 5.6 s, takes 75 MB of memory idle
  instead of 800 MB, returns a job's result in 60 ms instead of 84 ms (87 ms instead of 112 ms on a simulated
  qubit), and runs about 1.3 to 1.4 times as many queued jobs a second.
- The deb needs glibc 2.39 or newer (Ubuntu 24.04, Debian 13).
- Without the packages, install it with `cargo install`, no longer with `uv`. Releases no longer ship qrace-control and
  qrace-tuner wheels.
- `--workers`, and `qrace-backend serve --reload`, are accepted but have no effect, and `qrace-backend` says so as it starts.
  `WEB_CONCURRENCY` is not read.
- A preprocessed job's metadata is kept as JSON instead of a Python pickle. A job still waiting to execute after an
  upgrade is preprocessed again from its uploaded file, and so it is after a rollback to 2027.01.0-rc.3 or a later
  Python release. Rolled back to 2027.01.0-rc.2 or earlier, such a job fails; drain the queue first.
- A worker whose stage runs past its time limit and cannot be interrupted fails the job and exits, and `qrace-backend start`
  restarts it at once.
- A shot's memory holds registers of 64 or more classical bits whole.
- Errors that the Python backend reported as a bare Python exception, such as a `KeyError`, in logs and a
  recalibration's `error`, are worded differently.
- The proxy to MSS is taken from the environment's variables only, not from the macOS system settings.

### Removed

- Removed the Python backend and its dependencies.

## [2027.01.0-rc.3] - 2026-12-23

### Fixed

- Fixed a job waiting to execute failing after a rollback from the Rust backend: one whose experiments' metadata
  is not there is preprocessed again from its uploaded file.
- Fixed `calib_device_config.example.toml` giving the example device's couplers no control and target qubits or
  parking currents, which stopped a recalibration of the examples at qrace-tuner's config check

## [2027.01.0-rc.2] - 2026-12-23

### Added

- Added gate modifiers, `for`, `while`, `if` and `switch` on values known before the circuit runs, subroutines, aliases,
  classical variables, `qelib1.inc`, `end`, pragmas and the pulse-level `scale` instructions to what a circuit may hold.
  A circuit writes out at most 100,000 operations. An `if` on a measured bit is refused, as the device does not
  threshold measurements.

### Removed

- Removed `openpulse`, and with it `openqasm3` and antlr: qrace-control reads each circuit
- Removed the quantify executor and, with it, qblox-scheduler, qblox-instruments, tergite-twin and their dependencies,
  the `quantify`, `tuner` and `bragi` extras, and the calibrators `tuner` (tergite-tuner) and `bragi` (bragi-quantum)
- Removed the settings `QRACE_BACKEND_EXECUTOR_TYPE`, `QRACE_BACKEND_ARE_CLUSTERS_RESETTABLE` and `QRACE_BACKEND_SHOULD_RESTORE_CURRENTS`, which only
  the quantify executor used
- Removed the logs of each schedule's timing table and Q1ASM programs from an experiment's folder; it logs the program
  of each circuit instead

### Changed

- Changed the backend to give qrace-control each circuit as it was written, with a device configuration of the device's
  calibration, where it parsed the circuit and wrote a program of its own. Results, durations and the published
  `defcal`s are unchanged. The upload check and preprocessing take about an eighth of the time they did.
- Changed the reasons of some refusals, those of syntax errors among them, which are now qrace-control's; a syntax error in
  a `cal` block now has its line and column
- Changed what is refused: an index that is not a whole number, as `q[0.5]`, which was cut down to one, a register
  declared twice, a `defcal` of `reset` or of `measure`, an
  assignment to a classical bit of other than a measurement, a capture or a subroutine's result, and a circuit that
  nests blocks, calls and calibrations more than 64 deep in all or takes more than 10 million steps to convert, so
  that no circuit can crash or tie up the API
- Changed the pulse limits to count a `barrier;` in a `cal` block that names no frame as it is played, lining up every
  frame of the block, so such a shot's blocks may count as longer
- Changed qrace-control to a dependency of the backend
- Changed qrace-tuner to a dependency of the backend, and the default `QRACE_BACKEND_CALIBRATOR` from `tuner` to
  `qrace-tuner`; the installers ship its wheel, built as qrace-control's is
- Changed `quantify-config.json` to `hardware-config.json`, `quantify-metadata.yml` to `instruments.yml`, and their
  settings to `QRACE_BACKEND_HARDWARE_CONFIG_FILE` and `QRACE_BACKEND_INSTRUMENTS_FILE`. The old names are not read. The files' formats are
  unchanged. An env file or variable that still has the old keys, or `QRACE_BACKEND_EXECUTOR_TYPE` other than `qrace-control`, is
  refused, naming the key that replaced it.
- Changed a device with a dummy cluster to need a simulated chip, `[simulator.chip]`; without one it refuses to start

### Fixed

- Fixed the qrace-control executor's shots ending at their last gate, 4 ns sooner than the quantify executor's, which gave
  jobs a shorter estimated duration
- Fixed `GET /bookings` sorted by `metadata`, or another name of the model that is no column, failing with 500; it
  is refused with 400, as a field that does not exist is
- Fixed `.env.example` giving `none` as the default `QRACE_BACKEND_CALIBRATOR`
- Fixed the discrimination of a qubit numbered below 10, whose LDA discriminator, keyed `q06` as qubits are named, was
  looked up as `q6`; either key is now found

## [2027.01.0-rc.1] - 2026-12-23

### Added

- Added `ROADMAP.md`: a calibrator interface that every executor shares, an extra for each control stack, so
  that a device installs only its own, and an executor and calibrator on qrace-control and qrace-tuner
- Added the qrace-control executor, `QRACE_BACKEND_EXECUTOR_TYPE=qrace-control`, installed by the `qrace-control` extra. It
  compiles each circuit, gate-level or pulse-level, as an OpenQASM 3 program whose `defcal`s play the
  quantify executor's pulses, runs it with qrace-control's driver, and saves its acquisitions as the quantify
  executor does. A simulated device runs it on qrace-control's twin of its chip. It has no calibrator yet.
- Added qrace-control to the installers, and its wheels for Linux and macOS to each release, built from the
  commit `uv.lock` pins by `pkg/build-qrace-control.sh`; building them needs Rust. GitLab CI runs the
  qrace-control executor's tests.
- Added `flux_phase_bins` to a simulated chip: qrace-control's twin rounds a CZ's carrier phase to that many bins a
  turn, 64 by default as tergite-twin does, so a shot of 20 CZs takes some 15 ms where it took 100; 0 plays it
  exactly.
- Added the qrace-control executor's published frames and `defcal`s, of `x`, `sx`, `rz` and `cz`: the samples and
  phase shifts its gates play, so that a job's copy of one plays what the gate plays.
- Added the qrace-tuner calibrator, `QRACE_BACKEND_CALIBRATOR=qrace-tuner`, installed by the `qrace-tuner`
  extra, on the qrace-control executor. It reads tergite-tuner's device and SPI configs, and a node config of
  qrace-tuner's nodes, runs tergite-tuner's nodes of a recalibration, and keeps its results beside the
  seed for the next. A simulated chip's twin emulates the metadata's SPI rack, so the tuner parks its couplers
  on the chip. A coupler's `cz_mixer_frequency`, 4.4 GHz, says its CZ plays through the mixer tergite-tuner
  assumes. On the twin, a recalibration from rough guesses, CZ included, takes 7.5 minutes, where
  tergite-tuner's takes 17 on fewer points. The executor parks the twin's couplers at their calibrated
  currents when it starts, as a real rack keeps them.

### Fixed

- Fixed two measurements into one bit on the qrace-control executor: they started together; the second now
  follows the first, as on the quantify executor.
- Fixed `set_phase` in a `cal` block on the quantify executor: it sets the frame's phase, as OpenPulse says,
  undoing the `rz`s, CZ phase corrections and shifts before it. It reset the clock's phase instead, which also
  dropped the phase the carrier had turned through since the shot began.

### Changed

- The qrace-control executor times a program as late as possible, as the quantify executor does: a gate ends as the
  next on its qubits starts, and each qubit's last gate ends with the circuit.
- Changed the core backend to install no control stack: qblox-scheduler, qblox-instruments,
  tergite-twin and what only they need moved to the new `quantify` extra, which `tuner` and
  `bragi` install too. A device whose executor is not installed refuses to start, naming the
  extra.
- Changed the calibrators' interface, `Calibrator`, to `libs/quantum_executor/base/calibrator.py`,
  free of any control stack, on the hardware of the executors each runs on. A device whose
  calibrator does not run on its executor refuses to start, naming both.
- Changed the experiment logger to log only messages; the quantify executor's own logs its
  schedules' timing tables and Q1ASM programs.

## [2026.12.0-rc.5] - 2026-12-18

### Changed

- Changed a simulated device's `seed` into its chip's `noise_seed`, under `[simulator.chip]`, so that the chip's section
  says all it does; a `seed` in `[simulator]` is now refused, naming where it went

### Fixed

- Fixed a new installation of 2026.12.0-rc.4 failing to start a simulated device, as it takes tergite-twin 2026.12.5,
  which moved the twin's seed onto its chip

## [2026.12.0-rc.4] - 2026-12-17

### Added

- Added a `seed` to a simulated device's `[simulator]` section, with which its runs repeat; its shots were fresh on every
  start, so a recalibration on it could fail now and then

### Changed

- Changed a simulated device to refuse to start if its quantify config wires the chip to a module that the quantify
  metadata's cluster lacks; it started all the same

### Fixed

- Fixed a new installation of 2026.12.0-rc.3 failing to start, as it takes tergite-twin 2026.12.3, which replaced the API
  the backend used

## [2026.12.0-rc.3] - 2026-12-17

### Changed

- Changed a simulated device's coupler current to move its qubits' readout resonators too, which split where the coupler
  crosses them; they stayed still whatever the current

### Fixed

- Fixed a recalibration with tergite-tuner taking every coupler to -25 mA if the SPI rack had been restarted, as it set
  the range of the rack's outputs; it now keeps their currents

## [2026.12.0-rc.2] - 2026-12-17

### Added

- Added the `bragi` extra and `QRACE_BACKEND_CALIBRATOR="bragi"`, which recalibrates the device with bragi-quantum on its own
  cluster and quantum device, from the tuner's device config, and looks for a CZ's frequency and amplitude with a pulse of
  half the CZ's duration; it leaves the couplers' currents as they are
- Added bragi-quantum to the installers, and its wheels to each release, as it is not on PyPI yet
- Added `phase_directions` to the device config, where a phase shift moves each qubit's carrier, `"ahead"` or
  `"behind"`, which jobs and both calibrators follow; it was fixed by the side the drive's LO sits on, and replaces
  `reverse_phase_qubits`, which still loads with a deprecation warning

### Changed

- Changed tergite-tuner from a dependency to the `tuner` extra, `pip install "qrace-backend[tuner]"`, and added the
  `QRACE_BACKEND_CALIBRATOR` setting, `tuner` by default or `none`; a device whose calibrator is not installed refuses to start
- Changed the scheduler from quantify-scheduler, which is no longer maintained, to qblox-scheduler 1.0.0b6. The quantify
  config's `config_type` is now `"QbloxHardwareCompilationConfig"`; quantify-scheduler's import path of it still loads,
  with a deprecation warning
- Updated the dependencies with known vulnerabilities, among them cryptography 50, PyJWT 2.15, Starlette 1 and Pillow 13;
  the OpenAPI spec's `ValidationError` now also lists the `input` and `ctx` that FastAPI describes
- Changed simulated devices to play on tergite-twin's digital twin of their dummy cluster, which runs the Q1 programs,
  waveforms and NCO and LO settings the driver uploads, where before a stand-in component read the compiled schedule and
  skipped the drivers and the hardware config's wiring; a resonator's `amplitude` and `phase` are now refused

### Fixed

- Fixed every recalibration after a device's first failing: the tuner's results it starts from were kept with a null for
  each value the tuner had not set, which replaced its device config's, such as the readout's durations
- Fixed `reverse_phase_qubits` having no effect on a recalibration with tergite-tuner, whose CZ phase corrections were
  negated by the tuner and again by the backend; recalibrate the couplers of such a device
- Fixed `ry`, `y` and `h` turning about the wrong axis after an `rz` on a qubit whose drive LO sits below its frequency
- Fixed a recalibration running on past `QRACE_BACKEND_MAX_RECALIBRATION_QUEUE_TIME` when its calibrator caught the time limit's
  error, as a calibration's fits catch every `Exception`

## [2026.12.0-rc.1] - 2026-12-04

### Changed

- Changed `DELETE /users/{user_id}` so that MSS can erase a user even while the device is offline, where before it got
  503. It and `DELETE /me` now keep the user's ended bookings and jobs without their id rather than with it, and succeed
  for a user already erased rather than answering 404

## [2026.11.0] - 2026-12-02

This is part of the tergite release v2026.11.0.

### Added

- Added the device's `pulse_limits` to what it sends MSS on start, `null` for a device that takes no pulse-level jobs,
  where before users could learn a limit only from a job refused for going beyond it
- Added `max_clbits` to the backend config's `[general_config]`, the most classical bits a circuit may have, as the
  device's readout instruments can acquire per shot; it is 1024 if left out, and a circuit with more is refused at
  upload
- Added `docs/how_circuits_run.md`, on what the backend does to a circuit that can change a job's results: when its
  gates run, the 4 ns grid, resets and the phase turned on drives whose LO sits below the qubit
- Added the `qrace-backend` command to the package, so `uv tool install` installs qrace-backend from its repository with its migrations,
  where before only the deb and macOS installers ran it outside a checkout
- Added the events the backend sends MSS over its websocket, `DeviceEvent` with its `Device`, `DeviceCalibration`,
  `Job` and `DeviceSwitchData`, and MSS's `EventResponse`, to the OpenAPI spec, so that MSS generates its models of them
- Added the job file, `JobFile` with its `CircuitJobParams` and `QasmCircuit`, to the OpenAPI spec, as the JSON the
  upload to `POST /jobs` carries, so a client generates it rather than writing it by hand
- Added `QRACE_BACKEND_SHOULD_RECALIBRATE_AT_START`, off by default: a device now starts with its calibration seed and first
  recalibrates an interval later, where before every start ran tergite-tuner for minutes before any job; set it to
  recalibrate at start as before
- Added simulated devices as simulated chips: a `[simulator.chip]` section of a chip's true parameters, couplers with
  their parametric CZ among them, puts it behind a device's dummy clusters, which play each schedule compiled for them
  on it, so its jobs run through quantify's whole path and tergite-tuner calibrates it as it would real hardware
- Added how a gate-level job ran to the result it sends MSS: its shots, `meas_level`, `meas_return` and each circuit's
  name and number of classical bits, so the SDK reads a job's result back without its payload
- Added gate-level jobs: `POST /jobs` takes OpenQASM 3 circuits, with `shots`, `meas_level` and `meas_return`,
  in place of a qobj, and the quantify executor and the simulators compile them with the device's own
  calibration; their memory has a qobj's shapes, each measurement in its circuit's classical bit
- Added pulse-level jobs on the quantify executor: a gate-level job's OpenQASM 3 may hold OpenPulse `cal`
  blocks and `defcal`s, which play OpenPulse's waveforms and capture IQ points on the frames each device
  publishes (`q12_drive`, `q12_readout`, `q12_q13_coupler`); the simulators refuse them
- Added limits to pulse-level jobs: a device takes them only from projects MSS says may send them, as
  `is_pulse_allowed` on asking for a job's token, and only within the `pulse_limits` of its backend config,
  checked at upload and before they run; a device without `pulse_limits` refuses them all
- Added each device's frames and its gates' `defcal`s to the calibration it sends MSS, where it takes pulse-level
  jobs: x, sx, rz and cz as the quantify executor plays them, sample for sample, which a job may copy or override
- Added `dev/check_gate_level.py`, which checks the configs of each device env file for gate-level jobs,
  without the instruments: missing calibration or LDA values, couplers whose CZ plays no pulse, and ports the
  compiler refuses or whose LO puts an NCO beyond ±500 MHz
- Added a systemd watchdog to `qrace-backend@.service`, `WatchdogSec=60s`: `qrace-backend start`, and a `qrace-backend worker` its unit runs alone,
  tell systemd they are alive while on time, so a hung one is restarted
- Added `GET /health`, unauthenticated, which `qrace-backend start` asks every 5 s, killing an API that misses 3 in a row, as a
  hung event loop left it running but deaf
- Added `QRACE_BACKEND_MAX_WORKER_START_TIME`, 10 minutes by default and 0 for none: `qrace-backend start` kills a worker that has not
  finished starting by then, e.g. stuck connecting to the clusters, which went unnoticed
- Added `<seed>.tuner.json` beside the calibration seed file, tergite-tuner's results of the last recalibration, which
  the next one starts from, as tergite-tuner keeps nothing between its sessions
- Added `QRACE_BACKEND_MAX_EXECUTION_QUEUE_TIME`, a day by default and 0 for none: a preprocessed job waiting longer to execute,
  e.g. for room between bookings, is failed and its user told, where it waited indefinitely
- Added `QRACE_BACKEND_MAX_WORKER_WAIT_TIME`, the longest a worker with nothing to do waits before looking again, which bounds
  how late a lost wake-up, a due recalibration or a dead worker's job is noticed; default 5 seconds, as before
- Added GitLab jobs that, on a `v*` tag, build the debs and macOS packages, upload them to the package registry and link
  them from the GitLab release; the macOS ones run where `PUBLISH_MACOS_ARM64` is `true`, on a runner tagged `macos`
- Added amd64 debs, for Debian 13 and Ubuntu 24.04 onwards, and macOS arm64 packages, `qrace-backend` and
  `qrace-backend-simulator`, running each backend instance, named for its `DEFAULT_PREFIX`, as a `qrace-backend@<name>` service
  set up by `qrace-backend-provision`
- Added `qrace-backend start`, the default command, to the Nuitka binary, which runs the API, one worker for preprocessing,
  executions and recalibrations, and `--light-workers` (default 1) for postprocessing as one process tree
- Added `--env-file`, given once per device, to `qrace-backend start`, `serve` and `worker`, which serves several devices from one
  process, each device's API under `/<DEFAULT_PREFIX>/`, with a heavy worker per device and light workers shared by all
- Added `--workers` to `qrace-backend start` and `serve`, the number of API processes, defaulting as uvicorn does to
  `$WEB_CONCURRENCY` or 1; `QRACE_BACKEND_ENV_FILE` may name several env files, separated as in PATH, as `--env-file` does
- Added `QRACE_BACKEND_<NAME>` env variables, e.g. `QRACE_BACKEND_MAX_IDLE_TIME`, which set every device's `<NAME>`, and
  `QRACE_BACKEND_<PREFIX>_<NAME>`, e.g. `QRACE_BACKEND_LOKE_MAX_IDLE_TIME`, one device's over them

### Changed

- Changed tergite-tuner to its final 2026.10.0 release, from its release candidates
- Changed recalibration to run tergite-tuner on the executor's own transmons and coupler edges, now tergite-tuner's
  `ExtendedTransmon` and a `CouplerEdge` built on its `ExtendedCompositeSquareEdge`, which the tuner sets back after
  each node; before, the executor gave up its transmons to the tuner and the next job had to reload its quantum device
- Changed recalibration to run tergite-tuner on the executor's own cluster and coordinator, which the tuner leaves open,
  where before the tuner closed every cluster and the next job had to reconnect them
- Changed a circuit's `num_clbits` in a job file to be optional, the circuit having its OpenQASM's classical bits when
  it is left out, where before a job file without it was refused at upload with 400
- Changed a circuit the device cannot run, such as one that is not valid OpenQASM 3, has more qubits than the device or
  a CZ on uncoupled qubits, to be refused at upload with 422, its detail giving the circuit's index and a syntax error's
  line and column, where before the job was taken and failed in preprocessing; a gate on an uncalibrated qubit still
  fails in preprocessing, as the device may be recalibrated while the job waits
- Changed the README back to a short quick start, and moved DESIGN.md's details into pages under `docs/` by reader:
  the dispatcher, MSS events, executors and deployment, with the conventions in CONTRIBUTING.md
- Changed a pulse-level block to hold up only the qubits its frames play on, where before it held up every qubit of the
  circuit; gates on other qubits now run beside it
- Changed the linting from black, isort and pyflakes to ruff, which formats, sorts the imports and finds what
  pyflakes did; contributors run `ruff format` and `ruff check` where they ran the three
- Changed the default `.env`, and a relative `QRACE_BACKEND_ENV_FILE`, to be read from the folder qrace-backend starts in, where before
  they were read from beside `settings.py`
- Changed the calibration and the jobs the backend sends MSS to carry only the fields their models declare, where
  before they also passed on any other key a calibration seed or a job held
- Changed the debs and macOS packages to install uv's own build of Python with the dependencies `uv.lock` pins and the
  backend installed into it, where before they installed Nuitka's standalone build; a release builds them in minutes
  rather than in nearly two hours, and the deb is 305 MB, where Nuitka's was 426 MB
- Changed recalibration to run tergite-tuner on the SPI rack the quantify metadata lists, a real one on its serial port,
  where before it always ran a dummy rack and so never set a coupler's current
- Changed which qubit of a coupler gets each of its CZ's phase corrections to the roles tergite-tuner's device config
  gives it, `control_qubit` and `target_qubit`, kept in the calibration; before, the even-numbered qubit was taken as
  the control, so a device configured otherwise had its corrections swapped
- Changed the `basis_gates` each device publishes to MSS to the gates gate-level jobs are transpiled to (rz, sx,
  x, rx, measure, reset and delay, and cz where it has couplers), from the names of its config's gate settings
- Changed `POST /jobs` to take OpenQASM 3 circuits only, deleting the qobj path: an older SDK's qobj job is now
  refused with 400, "the backend takes OpenQASM 3 circuits only, not a qobj", so send circuits, pulses as OpenPulse
- Changed the backend to install as one package with no extras, one `qrace-backend` binary replacing `qrace-backend` and `qrace-backend.simulator`,
  and deleted the qiskit-dynamics simulators: `QRACE_BACKEND_EXECUTOR_TYPE=qiskit_pulse_1q`/`qiskit_pulse_2q` is now refused, a
  simulated device being executor type `quantify` with a `[simulator]` section in its backend config
- Changed the simulated devices' names, and their example seeds', to `sim_1q` and `sim_2q`, as `qrace-backend-provision` calls
  them; a device provisioned before keeps the name its backend config gives it
- Changed a tag's GitHub release notes, which only said "See CHANGELOG.md.", to its CHANGELOG.md section; a tag
  without one now fails the release workflow before it builds anything
- Gave every public function and class a Google-style docstring, saying what it does for the caller, its arguments,
  what it returns and what it raises
- Changed the expired MSS nonces to be deleted by the workers as they look for work, instead of by every request
  from MSS
- Changed `GET /jobs` to list 100 jobs unless `limit` asks for more, up to 1000, where it listed all of them; page
  through with `skip`
- Changed the job supervisor log to plain lines, as Python's logging writes them, without the ANSI colour codes
- Changed a recalibration's calibration to hold every stored value, not only those the run set, so it no longer
  fails on values the run leaves alone, such as `acq_delay`, with tergite-tuner's exact `read_result` matching
- Changed the jobs to be kept in the bookings database, `QRACE_BACKEND_BOOKING_DB_URL`, instead of Redis; jobs stored in
  Redis before upgrading are no longer listed, so let the queues empty first
- Changed whether a device is switched off to be kept in the bookings database instead of Redis; a device switched
  off before upgrading is on after it, so switch it off again
- Changed the device parameters and MSS's request nonces to be kept in the bookings database instead of Redis
- Changed the bookings database to be created and upgraded with Alembic as the API and the workers start, instead of by
  SQLModel; an existing one is kept as it is, but for its unused `user.password` column, which is dropped
- Changed the 422 for a booking that starts in the past or lasts outside the device's limits to give its message
  as `detail`, as the other errors do, instead of pydantic's list of errors
- Changed the workers to take their jobs and recalibrations from the bookings database instead of RQ's queues, and
  `qrace-backend rq --kind` to `qrace-backend worker --kind`; work queued in RQ before upgrading is dropped, so let the queues empty first.
  An idle worker waits on a UDP port of 127.0.0.1, which the API wakes it on
- Changed a booker's job submitted before their booking to run in it, ahead of other users' jobs, instead of waiting
  behind them
- Changed the settings to be read with pydantic-settings: the `QRACE_BACKEND_` names are the same, but now match whatever their
  case, and an empty value counts as unset rather than as an empty string
- Changed the backend to keep no password for a user: it hashed the one MSS sends and checked it nowhere, so
  `bcrypt` is no longer needed
- Moved `start_backend.sh` to `dev/start_backend.sh`, with the other development tooling; it runs from any folder as before
- qrace-backend needs Python 3.13 or later, and its debs and macOS packages are built with it: on 3.12 a Nuitka build
  raised TypeError where anyio sorts exception groups, as CPython 3.12 refuses compiled functions there
- Changed `start_backend.sh` to run `main.py start`, after decrypting a SOPS env file, instead of the API and six RQ
  workers itself; it no longer installs sops, and `QRACE_BACKEND_DEBUG` and `QRACE_BACKEND_UVICORN_LOG_LEVEL` are gone with its uses of them
- Renamed `dot-env-template.txt` to `.env.example`, which now also documents the env variables and serving several
  devices
- Changed every env variable and env file key the backend reads to its `QRACE_BACKEND_` name, e.g. `QRACE_BACKEND_DEFAULT_PREFIX`: a bare
  one is no longer read, and in an env file is an error, and `QRACE_BACKEND_ENV_FILE` replaces `ENV_FILE`
- Renamed the settings `QRACE_BACKEND_PORT` and `QRACE_BACKEND_MACHINE_ROOT_URL` to `PORT` and `MACHINE_ROOT_URL`, so their variables and
  env file keys stay `QRACE_BACKEND_PORT` and `QRACE_BACKEND_MACHINE_ROOT_URL`
- Changed the API to start without building a quantum executor or importing quantify, in about 2 s and 80 MB
  instead of 10 s and 330 MB; a broken quantify config or metadata file now fails the heavy worker's start instead
- Removed Redis, which nothing needs since tergite-tuner 2026.10.0rc2: `QRACE_BACKEND_RQ_REDIS_URL` and the `QRACE_BACKEND_REDIS_*`
  settings are ignored, and the deb and `qrace-backend-provision` no longer ask for one
- Removed RQ and `QRACE_BACKEND_MAX_GENERAL_QUEUE_TIME`, and the `storage_id` of jobs and the RQ job ids of bookings, which only
  RQ's queues read; macOS no longer needs `OBJC_DISABLE_INITIALIZE_FORK_SAFETY`, as nothing forks
- Removed `QRACE_BACKEND_JOBS_STORE_CLEAN_INTERVAL`: a job older than `QRACE_BACKEND_JOBS_STORE_TTL` is deleted as another is stored
- Removed `QRACE_BACKEND_REQUEST_LOG_TTL` and `QRACE_BACKEND_REQUEST_LOG_CLEAN_INTERVAL`, with the two weeks of requests the backend kept in
  Redis and read nowhere; MSS's nonces are still kept for `MSS_NONCE_TTL`
- Removed `QRACE_BACKEND_IS_ASYNC`, which ran each job inside the API request that queued it; the jobs run on the workers only
- Removed `qrace-backend.service` and `start_backend.sh`'s conda-based systemd mode, which the packages replace
- Removed the Docker image and its release jobs; the debs and macOS packages, or `qrace-backend` from a checkout, run the backend
- Replaced the async websocket MSS connection with a blocking synchronous one, removing
  the `asyncio` event loop and `AsyncMssClient` complexity from the MSS service
- Made DB, MSS, and Redis connections singletons (cached per URL) to prevent port
  exhaustion from creating a new connection on every request or job execution
- Executor is now closed immediately after each RQ task completes to avoid `TIME_WAIT`
  socket accumulation under rapid job throughput

### Fixed

- Fixed `qrace-backend start` stopping every device when one worker stopped or got stuck: it now restarts that worker alone,
  after a delay doubling from 10 s to 5 minutes, and only the API stopping restarts the whole service
- Fixed a device staying offline in MSS after MSS restarted, until it had a job or calibration to report or `qrace-backend` was
  restarted; its heavy worker now reconnects it within about `QRACE_BACKEND_MSS_MAX_RECONNECTION_DELAY`
- Fixed a job's end being overwritten: a job cancelled while it postprocessed ended successful, one cancelled while it
  executed ended failed if the execution then failed, and a timed-out job reached MSS failed twice with two reasons
- Fixed deleting a job while a worker had it, as during its postprocessing, stopping that worker and so restarting the
  whole backend; the worker now drops the deleted job
- Fixed a booker's job that failed or was cancelled while it executed keeping the booker from ever counting as idle, so
  that no one else's job ran during that booker's bookings for the two weeks the job was kept
- Fixed cancelling or deleting a job while MSS was down or slow stalling the whole API, until `qrace-backend start` took it for
  stuck and restarted the backend
- Fixed devices that share a database, as the example env file's do, sharing their bookings: one device's booking
  refused overlapping bookings on the others and reordered their job queues; existing bookings go to the device that
  migrates the database
- Fixed the backend on PostgreSQL letting concurrent writes interleave: updates to a job could be lost, two bookings of
  the same slot could both be taken, and two processes could send MSS the same kept event
- Fixed a job uploaded twice at once, as to two API workers, being put back to the start of its queue by the second
  upload; that upload is refused with 409
- Fixed two recalibrations scheduled at once, as by two requests to `/recalibration/init`, leaving two schedules that
  each repeated
- Fixed each restart putting the next recalibration off by a whole `QRACE_BACKEND_DEFAULT_RECALIBRATION_INTERVAL`, so that a
  device restarted more often than that never recalibrated; a restart keeps the one already scheduled if it is due
  sooner
- Fixed `QRACE_BACKEND_JOBS_STORE_TTL` deleting jobs that had not ended, as one left waiting by a time limit of 0, without
  telling MSS; only ended jobs expire
- Fixed a job's uploaded file, preprocessed experiments, results file and experiment folder in the executor's data being
  kept forever on disk; they are deleted with the job, when it is deleted or expires
- Fixed the job supervisor log growing without bound; it is rotated past `QRACE_BACKEND_JOB_SUPERVISOR_LOG_MAX_BYTES` (10 MiB),
  keeping `QRACE_BACKEND_JOB_SUPERVISOR_LOG_BACKUP_COUNT` (5) backups
- Fixed every recalibration done being kept in the database forever; one that ended is deleted
  `QRACE_BACKEND_RECALIBRATIONS_TTL` (two weeks) after it ended, but for the device's last
- Fixed an expression that cannot be computed, as in `rx(1/0) $0;`, making the upload answer 500; it is refused with
  422, e.g. "gate rx has a parameter that cannot be computed: division by zero"
- Fixed a huge register, as `qubit[100000000] q;`, being made at upload before the circuit's qubits were counted, taking
  seconds and gigabytes of the API's memory; it is refused with 422, as is a bit register beyond the device's
  `max_clbits`
- Fixed `uv sync` and `uv tool install` picking Python 3.14, on which the pinned pydantic-core does not build;
  the package now requires Python 3.13
- Fixed a `.env` copied from `.env.example` stopping the backend at start, as its MSS URLs were placeholders;
  they are now the defaults, MSS at `http://localhost:8002`
- Fixed a circuit's qubits holding their state through another qubit's reset or measurement, as its gates ran one after
  the other; each now runs as late as the gates after it on its own qubits let it, as the SDK's pulse schedules did
- Fixed rz, a rotation's axis and a cal block's phase shifts turning the wrong way on a qubit whose drive LO sits below
  its frequency, as the qobj path's sign flip there went with it; they are negated there again, as the defcals' are
- Fixed MSS on PostgreSQL or SQLite never registering the backend's device, which repeated five of its config's
  values under names MSS does not declare, e.g. `num_qubits`; it, and `GET /static-properties`, now carry each once
- Fixed a device on clusters provisioned with `qrace-backend-provision --device cluster` failing to start, as its example configs
  disagreed on its qubits; they now describe one device, q12, q13 and q14 in a row, which runs on dummy clusters as
  given
- Fixed `qrace-backend start` from the debs and macOS packages, whose workers stopped as they started, unable to load openqasm3's
  and openpulse's parsers, which Nuitka left out, or to look for dask, which it excluded
- Fixed the packages' smoke test passing a heavy worker that stopped on any error but an import one, as rc.7's did on
  openqasm3's parser; it now fails on a worker that stops within its minute or logs a traceback
- Fixed gate-level jobs on clusters failing now and then with `Instrument with name q12_q13 does not exist` once the
  device's transmons or coupler edges had been made anew, as after a recalibration, or a coupler had left its
  calibration
- Fixed devices on dummy clusters, the simulated ones among them, failing recalibrations or jobs with "Assembly failed"
  when one `qrace-backend start` served several of them from one folder: their heavy workers each assembled in `./tmp.q1asm`, and
  now each runs in its device's own folder
- Fixed recalibrating a device with couplers, which failed at Ramsey 12: the node, run one qubit at a time, compiled a
  device holding the edge of a qubit it lacked; tergite-tuner 2026.10.0rc6, now required, leaves those couplers out
- Fixed the first wait before reconnecting to MSS being a second whatever `mss_max_reconnection_delay` said, which
  held every first retry to a second however low it was set
- Fixed a quantify job with `meas_return` avg failing in postprocessing, as its averaged results, which have no
  repetitions, could not be read back
- Fixed every quantify job after a recalibration failing with "'InstrumentCoordinator' object and its
  delegates have no attribute 'components'" until the heavy worker restarted; the executor reconnects its clusters
- Fixed a simulator job that measured some qubits but not those before them failing with "error during post processing";
  qiskit-dynamics returns a column for every memory slot up to the last, and the unmeasured ones are skipped
- Fixed a job cancelled with its job token, as the SDK cancels, staying pending in MSS for good; the
  cancellation is now sent to MSS, as every other change of a job's status is
- Fixed the GitHub release of a tag getting no installers: it is now published with them, as an immutable release
  took none once published
- Fixed a release candidate's GitHub release being published as the latest release; it is now a pre-release
- Fixed a packaged instance's quantify recalibration failing to rewrite its calibration seed, which provisioning put
  in the service's read-only `/etc/qrace-backend/<name>/`; it now goes in `/var/lib/qrace-backend/<name>/`, so move an existing one there
  and point `QRACE_BACKEND_CALIBRATION_SEED` at it
- Fixed the calibration a heavy worker publishes at start giving its couplers no control or target qubit; they are
  named from the device config's `coupling_dict`, and a coupler missing from it is refused at start
- Fixed a recalibration's results reaching only MSS and the seed file: jobs ran on the old qubit frequencies and were
  discriminated with the old calibration, which `/dynamic-properties` still served, until the heavy worker restarted
- Fixed a light worker serving several devices postprocessing the first device's jobs before any other's; it now
  takes the devices in turn
- Fixed a recalibration whose worker died or was killed showing as under way in `/recalibration/info` from then on;
  a heavy worker starting marks it failed
- Fixed an unreachable MSS stopping the workers, and failing a job that had succeeded when its results could not be
  sent; the workers keep the events MSS cannot take, in order, and send them once it can
- Fixed a reply from MSS being awaited past `QRACE_BACKEND_MSS_RESPONSE_TIMEOUT` while other messages kept arriving, each of
  which restarted the wait
- Fixed an event to MSS whose connection dropped before MSS replied timing out, which failed a job that had succeeded;
  the event is sent again on the new connection
- Fixed a restart of the API alone overwriting, in Redis and MSS, the calibration the heavy worker published, e.g. the
  simulators' trained discriminators, so that jobs were discriminated wrongly until the worker restarted; the heavy
  worker alone publishes the device's properties and calibration now
- Fixed `QRACE_BACKEND_ARE_CLUSTERS_RESETTABLE` being ignored: the quantify executor never reset its clusters, whatever it was set
  to
- Fixed bookings and recalibrations never taking effect: no release's workers ran RQ's scheduler, so a booking's
  start and end, and recalibration's start and repeats, never ran
- Fixed replayed MSS requests being accepted while the first was still running, or after it crashed: the nonce is
  now claimed before the route runs, instead of recorded after it
- Fixed cancelling a job leaving its rq job queued: cancellation looked for an rq job id that was never used, so the
  rq job still ran and took whatever job was next in its queue
- Fixed queue durations going negative: cancelling a job lowered the total duration of every queue it was not in,
  so the scheduler thought more time was free before a booking than there was
- Fixed the running job's time being left out of an execution queue's duration, so a job could be queued as fitting
  before a booking, or in what was left of one, when it did not
- Fixed switching one device off taking every device served from the same Redis offline
- Fixed devices on one Redis sharing their jobs, so one device listed, and could cancel, another's, and sharing one
  executor lock in the working folder; jobs stored before upgrading are no longer listed
- Fixed failed jobs not reaching MSS, and some staying `executing`: a job failing in preprocessing, execution or
  postprocessing, or too long for its booking, is now marked failed and sent to MSS
- Fixed one failed recalibration ending recalibration for good, and `/recalibration/cancel` not stopping a
  recalibration that was running; the interval now runs from one recalibration's start to the next's
- Fixed finished jobs being cancellable, which turned a successful or failed job `cancelled`, and deleting a
  cancelled job failing with a 500; cancelling a finished job now answers 406
- Fixed MSS admins being refused, with 401 or 404, the jobs and bookings of a device they had not yet fetched a
  job token from
- Fixed deleting a user leaving their running jobs to finish, and leaving other users' jobs waiting on the
  waitlist until a later booking ended, when the user's booking was under way
- Fixed two API workers being able to book the same slot, and a first request for a new user, or a duplicate
  `POST /users`, failing with 500 when it raced another; a duplicate user now answers 409
- Fixed `/switch/on` and `/switch/off` freezing every other request on their API worker, for up to 120 s, while
  they waited on MSS
- Fixed `GET /recalibration/info` failing with 500 when one recalibration was queued and another scheduled
- Fixed `/recalibration/init` scheduling a `start_timestamp` without a timezone in the server's local time, not UTC
- Fixed a backend config without `online_date` getting the time the backend was started, not when it was read
- Fixed a booker's job being queued when it fit the booking's whole length but not the time left in it, and a job
  whose booking ended during its preprocessing waiting on the waitlist for ever; it now goes to the normal queue
- Fixed recalibration with several clusters in the quantify metadata recalibrating the whole device once per
  cluster and keeping the last; as tergite_tuner works through one cluster, recalibration now refuses several
- Fixed misleading status codes: an offline device now answers 503, not 404; a job that does not exist 404, not
  403; and MSS refusing or not answering a request 502 or 504, not 500
- Fixed MSS-signed requests whose `x-mss-is-admin`, method or path could be changed in transit, as only the user,
  nonce and timestamp were signed; MSS must sign the new message too, so the two are upgraded together
- Fixed every job token being expired when issued on a device whose `QRACE_BACKEND_CURRENT_DATE` is in the past: its expiry is
  now counted from the real time, as PyJWT checks it
- Fixed a process building quantify executors for two configs failing with AttributeError on the second, which closed
  every cluster before the components cached for the first

### Contributors

- Martin Ahindura

## [2026.11.0-rc.18] - 2026-11-25

### Fixed

- Fixed `qrace-backend start` stopping every device when one worker stopped or got stuck: it now restarts that worker alone,
  after a delay doubling from 10 s to 5 minutes, and only the API stopping restarts the whole service

## [2026.11.0-rc.17] - 2026-11-25

### Fixed

- Fixed a device staying offline in MSS after MSS restarted, until it had a job or calibration to report or `qrace-backend` was
  restarted; its heavy worker now reconnects it within about `QRACE_BACKEND_MSS_MAX_RECONNECTION_DELAY`

## [2026.11.0-rc.16] - 2026-11-16

### Changed

- Changed recalibration to run tergite-tuner on the executor's own transmons and coupler edges, now tergite-tuner's
  `ExtendedTransmon` and a `CouplerEdge` built on its `ExtendedCompositeSquareEdge`, which the tuner sets back after each
  node; before, the executor gave up its transmons to the tuner and the next job had to reload its quantum device

## [2026.11.0-rc.15] - 2026-11-16

### Changed

- Changed recalibration to run tergite-tuner on the executor's own cluster and coordinator, which the tuner leaves open,
  where before the tuner closed every cluster and the next job had to reconnect them

## [2026.11.0-rc.14] - 2026-11-10

### Fixed

- Fixed a job's end being overwritten: a job cancelled while it postprocessed ended successful, one cancelled while it
  executed ended failed if the execution then failed, and a timed-out job reached MSS failed twice with two reasons
- Fixed deleting a job while a worker had it, as during its postprocessing, stopping that worker and so restarting the
  whole backend; the worker now drops the deleted job
- Fixed a booker's job that failed or was cancelled while it executed keeping the booker from ever counting as idle, so
  that no one else's job ran during that booker's bookings for the two weeks the job was kept
- Fixed cancelling or deleting a job while MSS was down or slow stalling the whole API, until `qrace-backend start` took it for
  stuck and restarted the backend
- Fixed devices that share a database, as the example env file's do, sharing their bookings: one device's booking
  refused overlapping bookings on the others and reordered their job queues; existing bookings go to the device that
  migrates the database
- Fixed the backend on PostgreSQL letting concurrent writes interleave: updates to a job could be lost, two bookings of
  the same slot could both be taken, and two processes could send MSS the same kept event
- Fixed a job uploaded twice at once, as to two API workers, being put back to the start of its queue by the second
  upload; that upload is refused with 409
- Fixed two recalibrations scheduled at once, as by two requests to `/recalibration/init`, leaving two schedules that
  each repeated
- Fixed each restart putting the next recalibration off by a whole `QRACE_BACKEND_DEFAULT_RECALIBRATION_INTERVAL`, so that a
  device restarted more often than that never recalibrated; a restart keeps the one already scheduled if it is due sooner
- Fixed `QRACE_BACKEND_JOBS_STORE_TTL` deleting jobs that had not ended, as one left waiting by a time limit of 0, without
  telling MSS; only ended jobs expire
- Fixed a job's uploaded file, preprocessed experiments, results file and experiment folder in the executor's data being
  kept forever on disk; they are deleted with the job, when it is deleted or expires
- Fixed the job supervisor log growing without bound; it is rotated past `QRACE_BACKEND_JOB_SUPERVISOR_LOG_MAX_BYTES` (10 MiB),
  keeping `QRACE_BACKEND_JOB_SUPERVISOR_LOG_BACKUP_COUNT` (5) backups
- Fixed every recalibration done being kept in the database forever; one that ended is deleted
  `QRACE_BACKEND_RECALIBRATIONS_TTL` (two weeks) after it ended, but for the device's last

## [2026.11.0-rc.13] - 2026-11-09

### Added

- Added the device's `pulse_limits` to what it sends MSS on start, `null` for a device that takes no pulse-level jobs,
  where before users could learn a limit only from a job refused for going beyond it

## [2026.11.0-rc.12] - 2026-11-06

### Added

- Added `max_clbits` to the backend config's `[general_config]`, the most classical bits a circuit may have, as the
  device's readout instruments can acquire per shot; it is 1024 if left out, and a circuit with more is refused at upload

### Changed

- Changed a circuit's `num_clbits` in a job file to be optional, the circuit having its OpenQASM's classical bits when it
  is left out, where before a job file without it was refused at upload with 400
- Changed a circuit the device cannot run, such as one that is not valid OpenQASM 3, has more qubits than the device or
  a CZ on uncoupled qubits, to be refused at upload with 422, its detail giving the circuit's index and a syntax error's
  line and column, where before the job was taken and failed in preprocessing; a gate on an uncalibrated qubit still
  fails in preprocessing, as the device may be recalibrated while the job waits

### Fixed

- Fixed an expression that cannot be computed, as in `rx(1/0) $0;`, making the upload answer 500; it is refused with
  422, e.g. "gate rx has a parameter that cannot be computed: division by zero"
- Fixed a huge register, as `qubit[100000000] q;`, being made at upload before the circuit's qubits were counted, taking
  seconds and gigabytes of the API's memory; it is refused with 422, as is a bit register beyond the device's `max_clbits`

## [2026.11.0-rc.11] - 2026-11-06

### Fixed

- Fixed a circuit with a syntax error outside its `cal` blocks failing its job with nothing after "is not valid
  OpenQASM 3:"; the reason now says where the error is and what, e.g. "line 4, column 0: missing ';' at 'cx'"
- Fixed a gate given the wrong number of parameters or qubits, as `rx q[0];`, failing its upload with a 500; the job is
  now taken and fails with e.g. "gate rx takes 1 parameter and 1 qubit, but got 0 parameters"

## [2026.11.0-rc.10] - 2026-11-06

### Changed

- Changed the README back to a short quick start, and moved DESIGN.md's details into pages under `docs/` by reader:
  the dispatcher, MSS events, executors and deployment, with the conventions in CONTRIBUTING.md

### Fixed

- Fixed `uv sync` and `uv tool install` picking Python 3.14, on which the pinned pydantic-core does not build;
  the package now requires Python 3.13
- Fixed a `.env` copied from `.env.example` stopping the backend at start, as its MSS URLs were placeholders;
  they are now the defaults, MSS at `http://localhost:8002`

## [2026.11.0-rc.9] - 2026-11-05

### Added

- Added `docs/how_circuits_run.md`, on what the backend does to a circuit that can change a job's results: when its
  gates run, the 4 ns grid, resets and the phase turned on drives whose LO sits below the qubit

### Changed

- Changed a pulse-level block to hold up only the qubits its frames play on, where before it held up every qubit of the
  circuit; gates on other qubits now run beside it

### Fixed

- Fixed a circuit's qubits holding their state through another qubit's reset or measurement, as its gates ran one
  after the other; each now runs as late as the gates after it on its own qubits let it, as the SDK's pulse schedules did
- Fixed rz, a rotation's axis and a cal block's phase shifts turning the wrong way on a qubit whose drive LO sits below
  its frequency, as the qobj path's sign flip there went with it; they are negated there again, as the defcals' are

## [2026.11.0-rc.8] - 2026-11-04

### Added

- Added the `qrace-backend` command to the package, so `uv tool install` installs qrace-backend from its repository with its migrations,
  where before only the deb and macOS installers ran it outside a checkout
- Added the events the backend sends MSS over its websocket, `DeviceEvent` with its `Device`, `DeviceCalibration`,
  `Job` and `DeviceSwitchData`, and MSS's `EventResponse`, to the OpenAPI spec, so that MSS generates its models of them

### Changed

- Changed the linting from black, isort and pyflakes to ruff, which formats, sorts the imports and finds what
  pyflakes did; contributors run `ruff format` and `ruff check` where they ran the three
- Changed the default `.env`, and a relative `QRACE_BACKEND_ENV_FILE`, to be read from the folder qrace-backend starts in, where before
  they were read from beside `settings.py`
- Changed the calibration and the jobs the backend sends MSS to carry only the fields their models declare, where
  before they also passed on any other key a calibration seed or a job held
- Changed the debs and macOS packages to install uv's own build of Python with the dependencies `uv.lock` pins and the
  backend installed into it, where before they installed Nuitka's standalone build; a release builds them in minutes
  rather than in nearly two hours, and the deb is 305 MB, where Nuitka's was 426 MB

### Fixed

- Fixed MSS on PostgreSQL or SQLite never registering the backend's device, which repeated five of its config's
  values under names MSS does not declare, e.g. `num_qubits`; it, and `GET /static-properties`, now carry each once
- Fixed a device on clusters provisioned with `qrace-backend-provision --device cluster` failing to start, as its example configs
  disagreed on its qubits; they now describe one device, q12, q13 and q14 in a row, which runs on dummy clusters as given
- Fixed `qrace-backend start` from the debs and macOS packages, whose workers stopped as they started, unable to load openqasm3's
  and openpulse's parsers, which Nuitka left out, or to look for dask, which it excluded
- Fixed the packages' smoke test passing a heavy worker that stopped on any error but an import one, as rc.7's did on
  openqasm3's parser; it now fails on a worker that stops within its minute or logs a traceback
- Fixed gate-level jobs on clusters failing now and then with `Instrument with name q12_q13 does not exist` once the
  device's transmons or coupler edges had been made anew, as after a recalibration, or a coupler had left its calibration

## [2026.11.0-rc.7] - 2026-11-04

### Added

- Added the job file, `JobFile` with its `CircuitJobParams` and `QasmCircuit`, to the OpenAPI spec, as the JSON the
  upload to `POST /jobs` carries, so a client generates it rather than writing it by hand

## [2026.11.0-rc.6] - 2026-11-04

### Added

- Added `QRACE_BACKEND_SHOULD_RECALIBRATE_AT_START`, off by default: a device now starts with its calibration seed and first
  recalibrates an interval later, where before every start ran tergite-tuner for minutes before any job; set it to
  recalibrate at start as before

## [2026.11.0-rc.5] - 2026-11-04

### Fixed

- Fixed devices on dummy clusters, the simulated ones among them, failing recalibrations or jobs with "Assembly failed"
  when one `qrace-backend start` served several of them from one folder: their heavy workers each assembled in `./tmp.q1asm`, and
  now each runs in its device's own folder

## [2026.11.0-rc.4] - 2026-11-04

### Added

- Added simulated devices as simulated chips: a `[simulator.chip]` section of a chip's true parameters, couplers with
  their parametric CZ among them, puts it behind a device's dummy clusters, which play each schedule compiled for them on
  it, so its jobs run through quantify's whole path and tergite-tuner calibrates it as it would real hardware
- Added how a gate-level job ran to the result it sends MSS: its shots, `meas_level`, `meas_return` and each circuit's
  name and number of classical bits, so the SDK reads a job's result back without its payload
- Added gate-level jobs: `POST /jobs` takes OpenQASM 3 circuits, with `shots`, `meas_level` and `meas_return`,
  in place of a qobj, and the quantify executor and the simulators compile them with the device's own
  calibration; their memory has a qobj's shapes, each measurement in its circuit's classical bit
- Added pulse-level jobs on the quantify executor: a gate-level job's OpenQASM 3 may hold OpenPulse `cal`
  blocks and `defcal`s, which play OpenPulse's waveforms and capture IQ points on the frames each device
  publishes (`q12_drive`, `q12_readout`, `q12_q13_coupler`); the simulators refuse them
- Added limits to pulse-level jobs: a device takes them only from projects MSS says may send them, as
  `is_pulse_allowed` on asking for a job's token, and only within the `pulse_limits` of its backend config,
  checked at upload and before they run; a device without `pulse_limits` refuses them all
- Added each device's frames and its gates' `defcal`s to the calibration it sends MSS, where it takes pulse-level
  jobs: x, sx, rz and cz as the quantify executor plays them, sample for sample, which a job may copy or override
- Added `dev/check_gate_level.py`, which checks the configs of each device env file for gate-level jobs,
  without the instruments: missing calibration or LDA values, couplers whose CZ plays no pulse, and ports the
  compiler refuses or whose LO puts an NCO beyond ±500 MHz

### Changed

- Changed recalibration to run tergite-tuner on the SPI rack the quantify metadata lists, a real one on its serial port,
  where before it always ran a dummy rack and so never set a coupler's current
- Changed which qubit of a coupler gets each of its CZ's phase corrections to the roles tergite-tuner's device config
  gives it, `control_qubit` and `target_qubit`, kept in the calibration; before, the even-numbered qubit was taken as the
  control, so a device configured otherwise had its corrections swapped
- Changed the `basis_gates` each device publishes to MSS to the gates gate-level jobs are transpiled to (rz, sx,
  x, rx, measure, reset and delay, and cz where it has couplers), from the names of its config's gate settings
- Changed `POST /jobs` to take OpenQASM 3 circuits only, deleting the qobj path: an older SDK's qobj job is now
  refused with 400, "the backend takes OpenQASM 3 circuits only, not a qobj", so send circuits, pulses as OpenPulse
- Changed the backend to install as one package with no extras, one `qrace-backend` binary replacing `qrace-backend` and `qrace-backend.simulator`,
  and deleted the qiskit-dynamics simulators: `QRACE_BACKEND_EXECUTOR_TYPE=qiskit_pulse_1q`/`qiskit_pulse_2q` is now refused, a
  simulated device being executor type `quantify` with a `[simulator]` section in its backend config
- Changed the simulated devices' names, and their example seeds', to `sim_1q` and `sim_2q`, as `qrace-backend-provision` calls
  them; a device provisioned before keeps the name its backend config gives it

### Fixed

- Fixed recalibrating a device with couplers, which failed at Ramsey 12: the node, run one qubit at a time, compiled a
  device holding the edge of a qubit it lacked; tergite-tuner 2026.10.0rc6, now required, leaves those couplers out
- Fixed the first wait before reconnecting to MSS being a second whatever `mss_max_reconnection_delay` said, which
  held every first retry to a second however low it was set
- Fixed a quantify job with `meas_return` avg failing in postprocessing, as its averaged results, which have no
  repetitions, could not be read back
- Fixed every quantify job after a recalibration failing with "'InstrumentCoordinator' object and its
  delegates have no attribute 'components'" until the heavy worker restarted; the executor reconnects its clusters
- Fixed a simulator job that measured some qubits but not those before them failing with "error during post
  processing"; qiskit-dynamics returns a column for every memory slot up to the last, and the unmeasured ones are skipped
- Fixed a job cancelled with its job token, as the SDK cancels, staying pending in MSS for good; the
  cancellation is now sent to MSS, as every other change of a job's status is

## [2026.11.0-rc.3] - 2026-10-31

### Changed

- Changed a tag's GitHub release notes, which only said "See CHANGELOG.md.", to its CHANGELOG.md section; a tag
  without one now fails the release workflow before it builds anything

## [2026.11.0-rc.2] - 2026-10-31

### Changed

- Gave every public function and class a Google-style docstring, saying what it does for the caller, its arguments,
  what it returns and what it raises

### Fixed

- Fixed the GitHub release of a tag getting no installers: it is now published with them, as an immutable release
  took none once published
- Fixed a release candidate's GitHub release being published as the latest release; it is now a pre-release

## [2026.11.0-rc.1] - 2026-10-31

### Added

- Added a systemd watchdog to `qrace-backend@.service`, `WatchdogSec=60s`: `qrace-backend start`, and a `qrace-backend worker` its unit runs alone,
  tell systemd they are alive while on time, so a hung one is restarted
- Added `GET /health`, unauthenticated, which `qrace-backend start` asks every 5 s, killing an API that misses 3 in a row, as a
  hung event loop left it running but deaf
- Added `QRACE_BACKEND_MAX_WORKER_START_TIME`, 10 minutes by default and 0 for none: `qrace-backend start` kills a worker that has not
  finished starting by then, e.g. stuck connecting to the clusters, which went unnoticed
- Added `<seed>.tuner.json` beside the calibration seed file, tergite-tuner's results of the last recalibration, which
  the next one starts from, as tergite-tuner keeps nothing between its sessions
- Added `QRACE_BACKEND_MAX_EXECUTION_QUEUE_TIME`, a day by default and 0 for none: a preprocessed job waiting longer to execute,
  e.g. for room between bookings, is failed and its user told, where it waited indefinitely
- Added `QRACE_BACKEND_MAX_WORKER_WAIT_TIME`, the longest a worker with nothing to do waits before looking again, which bounds
  how late a lost wake-up, a due recalibration or a dead worker's job is noticed; default 5 seconds, as before
- Added GitLab jobs that, on a `v*` tag, build the debs and macOS packages, upload them to the package registry and
  link them from the GitLab release; the macOS ones run where `PUBLISH_MACOS_ARM64` is `true`, on a runner tagged `macos`
- Added amd64 debs, for Debian 13 and Ubuntu 24.04 onwards, and macOS arm64 packages, `qrace-backend` and `qrace-backend-simulator`, running each
  backend instance, named for its `DEFAULT_PREFIX`, as a `qrace-backend@<name>` service set up by `qrace-backend-provision`
- Added `qrace-backend start`, the default command, to the Nuitka binary, which runs the API, one worker for preprocessing, executions and
  recalibrations, and `--light-workers` (default 1) for postprocessing as one process tree
- Added `--env-file`, given once per device, to `qrace-backend start`, `serve` and `worker`, which serves several devices from one
  process, each device's API under `/<DEFAULT_PREFIX>/`, with a heavy worker per device and light workers shared by all
- Added `--workers` to `qrace-backend start` and `serve`, the number of API processes, defaulting as uvicorn does to
  `$WEB_CONCURRENCY` or 1; `QRACE_BACKEND_ENV_FILE` may name several env files, separated as in PATH, as `--env-file` does
- Added `QRACE_BACKEND_<NAME>` env variables, e.g. `QRACE_BACKEND_MAX_IDLE_TIME`, which set every device's `<NAME>`, and
  `QRACE_BACKEND_<PREFIX>_<NAME>`, e.g. `QRACE_BACKEND_LOKE_MAX_IDLE_TIME`, one device's over them

### Changed

- Changed the expired MSS nonces to be deleted by the workers as they look for work, instead of by every request
  from MSS
- Changed the quantify extra's tergite-tuner to 2026.10.0rc3 or a later 2026.10 release, which keeps its sessions
  in memory instead of Redis
- Changed `GET /jobs` to list 100 jobs unless `limit` asks for more, up to 1000, where it listed all of them; page
  through with `skip`
- Changed the job supervisor log to plain lines, as Python's logging writes them, without the ANSI colour codes
- Changed a recalibration's calibration to hold every stored value, not only those the run set, so it no longer
  fails on values the run leaves alone, such as `acq_delay`, with tergite-tuner's exact `read_result` matching
- Changed the jobs to be kept in the bookings database, `QRACE_BACKEND_BOOKING_DB_URL`, instead of Redis; jobs stored in
  Redis before upgrading are no longer listed, so let the queues empty first
- Changed whether a device is switched off to be kept in the bookings database instead of Redis; a device switched
  off before upgrading is on after it, so switch it off again
- Changed the device parameters and MSS's request nonces to be kept in the bookings database instead of Redis
- Changed the bookings database to be created and upgraded with Alembic as the API and the workers start, instead of by SQLModel;
  an existing one is kept as it is, but for its unused `user.password` column, which is dropped
- Changed the 422 for a booking that starts in the past or lasts outside the device's limits to give its message
  as `detail`, as the other errors do, instead of pydantic's list of errors
- Changed the workers to take their jobs and recalibrations from the bookings database instead of RQ's queues, and
  `qrace-backend rq --kind` to `qrace-backend worker --kind`; work queued in RQ before upgrading is dropped, so let the queues empty first.
  An idle worker waits on a UDP port of 127.0.0.1, which the API wakes it on
- Changed a booker's job submitted before their booking to run in it, ahead of other users' jobs, instead of waiting
  behind them
- Changed the settings to be read with pydantic-settings: the `QRACE_BACKEND_` names are the same, but now match whatever their
  case, and an empty value counts as unset rather than as an empty string
- Changed the backend to keep no password for a user: it hashed the one MSS sends and checked it nowhere, so
  `bcrypt` is no longer needed
- Moved `start_backend.sh` to `dev/start_backend.sh`, with the other development tooling; it runs from any folder as before
- qrace-backend needs Python 3.13 or later, and its debs and macOS packages are built with it: on 3.12 a Nuitka build
  raised TypeError where anyio sorts exception groups, as CPython 3.12 refuses compiled functions there
- The debs and macOS packages install `qrace-backend` as Nuitka's standalone folder in `/usr/lib/<package>`, linked from the
  PATH, instead of a onefile binary that unpacked itself into a temporary folder on every start
- Changed `start_backend.sh` to run `main.py start`, after decrypting a SOPS env file, instead of the API and six RQ
  workers itself; it no longer installs sops, and `QRACE_BACKEND_DEBUG` and `QRACE_BACKEND_UVICORN_LOG_LEVEL` are gone with its uses of them
- Renamed `dot-env-template.txt` to `.env.example`, which now also documents the env variables and serving several devices
- Changed every env variable and env file key the backend reads to its `QRACE_BACKEND_` name, e.g. `QRACE_BACKEND_DEFAULT_PREFIX`: a bare
  one is no longer read, and in an env file is an error, and `QRACE_BACKEND_ENV_FILE` replaces `ENV_FILE`
- Renamed the settings `QRACE_BACKEND_PORT` and `QRACE_BACKEND_MACHINE_ROOT_URL` to `PORT` and `MACHINE_ROOT_URL`, so their variables and
  env file keys stay `QRACE_BACKEND_PORT` and `QRACE_BACKEND_MACHINE_ROOT_URL`
- Changed the API to start without building a quantum executor or importing quantify, in about 2 s and 80 MB
  instead of 10 s and 330 MB; a broken quantify config or metadata file now fails the heavy worker's start instead

### Fixed

- Fixed a packaged instance's quantify recalibration failing to rewrite its calibration seed, which provisioning put
  in the service's read-only `/etc/qrace-backend/<name>/`; it now goes in `/var/lib/qrace-backend/<name>/`, so move an existing one there
  and point `QRACE_BACKEND_CALIBRATION_SEED` at it
- Fixed the calibration a heavy worker publishes at start giving its couplers no control or target qubit; they are
  named from the device config's `coupling_dict`, and a coupler missing from it is refused at start
- Fixed a recalibration's results reaching only MSS and the seed file: jobs ran on the old qubit frequencies and were
  discriminated with the old calibration, which `/dynamic-properties` still served, until the heavy worker restarted
- Fixed a light worker serving several devices postprocessing the first device's jobs before any other's; it now
  takes the devices in turn
- Fixed a recalibration whose worker died or was killed showing as under way in `/recalibration/info` from then on;
  a heavy worker starting marks it failed
- Fixed a worker stuck in a call its time limit cannot interrupt, e.g. an instrument driver's, stalling its device until
  someone restarted the backend; `qrace-backend start` now kills a worker past its deadline, which restarts the backend
- Fixed an unreachable MSS stopping the workers, and failing a job that had succeeded when its results could not be
  sent; the workers keep the events MSS cannot take, in order, and send them once it can
- Fixed a reply from MSS being awaited past `QRACE_BACKEND_MSS_RESPONSE_TIMEOUT` while other messages kept arriving, each of
  which restarted the wait
- Fixed an event to MSS whose connection dropped before MSS replied timing out, which failed a job that had succeeded;
  the event is sent again on the new connection
- Fixed a restart of the API alone overwriting, in Redis and MSS, the calibration the heavy worker published, e.g. the
  simulators' trained discriminators, so that jobs were discriminated wrongly until the worker restarted; the heavy
  worker alone publishes the device's properties and calibration now
- Fixed `QRACE_BACKEND_ARE_CLUSTERS_RESETTABLE` being ignored: the quantify executor never reset its clusters, whatever it was set to
- Fixed bookings and recalibrations never taking effect: no release's workers ran RQ's scheduler, so a booking's
  start and end, and recalibration's start and repeats, never ran
- Fixed replayed MSS requests being accepted while the first was still running, or after it crashed: the nonce is
  now claimed before the route runs, instead of recorded after it
- Fixed cancelling a job leaving its rq job queued: cancellation looked for an rq job id that was never used, so the
  rq job still ran and took whatever job was next in its queue
- Fixed queue durations going negative: cancelling a job lowered the total duration of every queue it was not in,
  so the scheduler thought more time was free before a booking than there was
- Fixed the running job's time being left out of an execution queue's duration, so a job could be queued as fitting
  before a booking, or in what was left of one, when it did not
- Fixed switching one device off taking every device served from the same Redis offline
- Fixed devices on one Redis sharing their jobs, so one device listed, and could cancel, another's, and sharing one
  executor lock in the working folder; jobs stored before upgrading are no longer listed
- Fixed failed jobs not reaching MSS, and some staying `executing`: a job failing in preprocessing, execution or
  postprocessing, or too long for its booking, is now marked failed and sent to MSS
- Fixed one failed recalibration ending recalibration for good, and `/recalibration/cancel` not stopping a
  recalibration that was running; the interval now runs from one recalibration's start to the next's
- Fixed finished jobs being cancellable, which turned a successful or failed job `cancelled`, and deleting a
  cancelled job failing with a 500; cancelling a finished job now answers 406
- Fixed MSS admins being refused, with 401 or 404, the jobs and bookings of a device they had not yet fetched a
  job token from
- Fixed deleting a user leaving their running jobs to finish, and leaving other users' jobs waiting on the
  waitlist until a later booking ended, when the user's booking was under way
- Fixed two API workers being able to book the same slot, and a first request for a new user, or a duplicate
  `POST /users`, failing with 500 when it raced another; a duplicate user now answers 409
- Fixed `/switch/on` and `/switch/off` freezing every other request on their API worker, for up to 120 s, while
  they waited on MSS
- Fixed `GET /recalibration/info` failing with 500 when one recalibration was queued and another scheduled
- Fixed `/recalibration/init` scheduling a `start_timestamp` without a timezone in the server's local time, not UTC
- Fixed a backend config without `online_date` getting the time the backend was started, not when it was read
- Fixed a booker's job being queued when it fit the booking's whole length but not the time left in it, and a job
  whose booking ended during its preprocessing waiting on the waitlist for ever; it now goes to the normal queue
- Fixed recalibration with several clusters in the quantify metadata recalibrating the whole device once per
  cluster and keeping the last; as tergite_tuner works through one cluster, recalibration now refuses several
- Fixed misleading status codes: an offline device now answers 503, not 404; a job that does not exist 404, not
  403; and MSS refusing or not answering a request 502 or 504, not 500
- Fixed MSS-signed requests whose `x-mss-is-admin`, method or path could be changed in transit, as only the user,
  nonce and timestamp were signed; MSS must sign the new message too, so the two are upgraded together
- Fixed every job token being expired when issued on a device whose `QRACE_BACKEND_CURRENT_DATE` is in the past: its expiry is
  now counted from the real time, as PyJWT checks it
- Fixed a process building quantify executors for two configs failing with AttributeError on the second, which closed
  every cluster before the components cached for the first

### Removed

- Removed Redis, which nothing needs since tergite-tuner 2026.10.0rc2: `QRACE_BACKEND_RQ_REDIS_URL` and the `QRACE_BACKEND_REDIS_*`
  settings are ignored, and the deb and `qrace-backend-provision` no longer ask for one
- Removed RQ and `QRACE_BACKEND_MAX_GENERAL_QUEUE_TIME`, and the `storage_id` of jobs and the RQ job ids of bookings, which only
  RQ's queues read; macOS no longer needs `OBJC_DISABLE_INITIALIZE_FORK_SAFETY`, as nothing forks
- Removed `QRACE_BACKEND_JOBS_STORE_CLEAN_INTERVAL`: a job older than `QRACE_BACKEND_JOBS_STORE_TTL` is deleted as another is stored
- Removed `QRACE_BACKEND_REQUEST_LOG_TTL` and `QRACE_BACKEND_REQUEST_LOG_CLEAN_INTERVAL`, with the two weeks of requests the backend kept in
  Redis and read nowhere; MSS's nonces are still kept for `MSS_NONCE_TTL`
- Removed `QRACE_BACKEND_IS_ASYNC`, which ran each job inside the API request that queued it; the jobs run on the workers only
- Removed `qrace-backend.service` and `start_backend.sh`'s conda-based systemd mode, which the packages replace
- Removed the Docker image and its release jobs; the debs and macOS packages, or `qrace-backend` from a checkout, run the backend

## [2026.09.0-rc.1] - 2026-07-03

### Changed

- Replaced the async websocket MSS connection with a blocking synchronous one, removing
  the `asyncio` event loop and `AsyncMssClient` complexity from the MSS service
- Replaced Redis PubSub inter-process communication (between FastAPI and RQ worker
  processes) with direct singleton access to shared connection objects
- Made DB, MSS, and Redis connections singletons (cached per URL) to prevent port
  exhaustion from creating a new connection on every request or job execution
- Executor is now closed immediately after each RQ task completes to avoid `TIME_WAIT`
  socket accumulation under rapid job throughput

## [2026.06.0] - 2026-06-26

This is part of the tergite release v2026.06.0.

### Added

- Added `/switch/on`, `/switch/off` and `/switch/status` to control the ON/OFF of the device
- Added recalibration offering to the scheduler service, to start on startup
- Added recalibration endpoints to the API to restart (`/recalibration/init`),  
  view (`/recalibration/info`), and cancel (`/recalibration/cancel`) recalibration.
- Added the `tergite-tuner` library as a dependency
- Added the `name` on `QubitCalibration`, `short_name`, `full_name`, `control_qubit`  
  and `target_qubit` on `CouplerCalibration`.

### Changed

- Changed to use `uv` for managing dependencies due to the complicated hierarchy of
  dependencies in this project
- Moved the 'dev' dependencies from 'optional-dependencies' to 'dependency-groups' in
  pyproject.toml
- [BREAKING] optional-dependencies under the `quantify` group now explicitly conflict
  with those under the `qiskit` group meaning one can't use the same environment for both
- [BREAKING] Separated the Docker images produced for this project to have tags like
  `2026.06.0-qiskit`, `2026.06.0-quantify`, `latest-quantify`, `latest-qiskit`
- Removed the extra dependencies in pyproject that are not explicitly used by the code
- Changed base Docker image to python:3.12-bookworm-slim in Dockerfile

### Fixed

- Fixed errors when websocket fails to connect or disconnects while the server is running
- Fixed the 'sops command not found' error on startup when run in docker with encrypted env file
- Fixed meas mode avg issue in post-processing
- Fixed experiments sorted numerically to avoid mixup

### Contributors

- Martin Ahindura

## [2026.06.0-rc.4] - 2026-05-28

### Added

- Added `/switch/on`, `/switch/off` and `/switch/status` to control the ON/OFF of the device

## [2026.06.0-rc.3] - 2026-05-25

### Fixed

- Fixed the 'sops command not found' error on startup when run in docker with encrypted env file

## [2026.06.0-rc.2] - 2026-05-21

### Changed

- Changed to use `uv` for managing dependencies due to the complicated hierachy of
  dependencies in this project
- Moved the 'dev' dependencies from 'optional-dependencies' to 'dependency-groups' in
  pyproject.toml
- [BREAKING] optional-dependencies under the `quantify` group now explicitly conflict
  with those under the `qiskit` group meaning one can't use the same environment for
  both
- [BREAKING] Separated the Docker images produced for this project to have tags like
  `2026.06.1-qiskit`, `2026.06.1-quantify`, `latest-quantify`, `latest-qiskit`
- Removed the extra dependencies in pyproject that are not explicitly used by the code.
  These were originally put there to help the pip resolver when resolving nested dependencies.
- Changed base Docker image to python:3.12-bookworm-slim in Dockerfile

### Added

- Added recalibration offering to the scheduler service, to start on startup
- Added recalibration endpoints to the API to restart (`/recalibration/init`), 
  view (`/recalibration/info`), and cancel (`/recalibration/cancel`) recalibration.
- Added the `tergite-tuner` library as a dependency
- Added the `name` on `QubitCalibration`, `short_name`, `full_name`, `control_qubit`
  and `target_qubit` on `CouplerCalibration`.

## [2026.06.0-rc.1] - 2026-05-19

### Fixed

- Fixed errors when websocket fails to connect or disconnects while the server is running
- Meas mode avg issue in post-processing fixed 
- Experiments sorted numerically to avoid mixup 

## [2026.03.2] - 2026-03-26

### Added 

- Added a lo_freqs and drive_freqs to quantify experiment and change shift phase based on them.

## [2026.03.1] - 2026-03-17

### Added

- Added rq queue default timeouts set from environment vars 
  `MAX_EXECUTION_TIME`, `MAX_PREPROCESSING_TIME`, `MAX_POSTPROCESSING_TIME` and `MAX_GENERAL_QUEUE_TIME`

### Fixed

- Add beta qobj parameters for gaussian pulse for compatibility with new SDK-level drag instruction

## [2026.03.0] - 2026-03-16

- No Change

## [2025.12.0] - 2026-03-16

### Added

- Added decryption of `.env` file in the `qrace_backend_start.sh` script
- [BREAKING] Added the `PRIVATE_KEY_FILE`, `PRIVATE_KEY_PASSWORD` environment variables
- Added `PYTEST_ARGS` CI environment variable for use in CI
- Added SpiDAC controller for controlling the flux tunable couplers
- Added `REQUEST_LOG_TTL` and `REQUEST_LOG_CLEAN_INTERVAL` to control the rate at which request logs are cleared
- Added `JOBS_STORE_TTL` and `JOBS_STORE_CLEAN_INTERVAL` to control the rate at which old jobs data is cleared from redis store
- Added TTL on `RedisStore`
- Added motzoi parameter to the calibration config seed 
- Added clock phase resets for all drive channels before running each job

### Changed

- Removed the automatic clearing of the redis database on every startup
- Removed the JOB_EXECUTION_POOL_DIRNAME env variable
- [BREAKING] Removed the `MSS_APP_TOKEN` environment variable
- Changed connection to MSS to use RSA-secured websockets instead of RESTful HTTP requests
- Fixed issue with executor being re-initialized on every job submission
- Refactored SpiDAC code to be less dependent on global variables but to be fully dependent on the parent executor
- Replaced Gaussian pulse with DRAG pulse for quantify executor
- Changed `discriminate_results` in `quantum_job` to explicitly map quantify qubits ids to qobj qubit ids
- Changed `ShiftPhase` Instruction in Quantify to convert radians to degrees
- Changed quantify executor initialization to allow skipping cluster reset for stability

### Fixed

- Fixed 'Error 111 connecting to localhost:6379' when only RQ_REDIS_URL is provided
- Fixed KeyError 'edges' due to new version of networkx
- Fixed qobj to quantify scheduling mapping issue by adding barrier, dispatch and sync compensations in quantify executor
- Fixed SPI_Dac logic allowing to restore currents to values recorded before running a job 
- Fixed `WacqtCZPulse` Instruction for quantify backend to use SoftSquare pulse instead of numerical waveform
- Fixed `discriminate_results` in `quantum_job` scripts to properly process circuit_level acquisition requirements 

## [2025.09.1] - 2025-11-06

### Added

- Added `isort` check in the CI files
- Added `isort` in the `pre-commit-config.yaml` file
- Added `CURRENT_DATE` environment variable to mock the global current timestamp, useful during tests
- Added the `/bookings/config` endpoint to return the configuration for the booking service
- Added CURRENT_DATE environment variable for mocking global current timestamp in testing environments.
- Added filtering bookings at `/bookings` endpoint by `user_id`
- Added sorting bookings at `/bookings` endpoint by any field

### Fixed

- Fixed error "invalid value for log level" when starting the backend without specifying the `$UVICORN_LOG_LEVEL` env variable
- Fixed error failing qiskit-dynamics backend tests
- Fixed 'KeyError: 'Another instrument has the name: quantify'' in spi tests
- Fixed AttributeError: module 'bcrypt' has no attribute '**about**'
- Fixed 'SyntaxWarning: invalid escape sequence '\d''
- Fixed 'user of id ... not found' error when cancelling booking created by an MSS user

### Changed

- Changed `LOG_LEVEL` default value to 'ERROR'

## [2025.09.0] - 2025-10-02

### Added

- Install a pre-commit hook to run black
- Added a support for measurement level 1 for simulator for both single and avg modes
- Added a support for measurement level 1 for real backend for both single and avg modes
- Added authentication via JWT, with temporary JWT token generated by the backend instance
  and passed through MSS to the SDK
- Added support for booked time slots, on top of the first-in-first-out (FIFO) queue
- Added the following endpoints for the sake of handling bookings:
  - `/token` (POST)
  - `/users` (POST, GET)
  - `/users/{user_id}` (POST, GET, DELETE)
  - `/me` (DELETE, GET)
  - `/bookings` (POST, GET)
  - `/bookings/{booking_id}/cancel` (POST)
- BREAKING: Added authentication of requests from MSS by verifying that `x-mss-signature` is signed using MSS's private key
- Added canceling of jobs via MSS
- Added and adapted SpiDAC class from autocalibration package for coupler biasing
- Modify Quantify quantum executor by calling SpiDAC to bring up currents before running a schedule
- Add a placeholder Wacqt-two-qubit-gate function for Qobj to QuantifySchedule mapper with a flux port reference
- Add filtering bookings by minimum/maximum start timestamps

### Changed

- BREAKING: Changed authentication during job submission to use JWT token only
- BREAKING: Removed authentication of requests by referer's IP address
- BREAKING: Removed authentication of job-submission requests that would check that the API key
  submitted was associated with the job submitted
  - BREAKING: Removed the `/auth` endpoint
- BREAKING: Changed the return type of the `/jobs` POST endpoint to be the job in JSON as opposed to `{"message": string}`
- BREAKING: Added pagination to the `/jobs` GET endpoint, changing the return type
  to `{"data": []object, limit: number, skip: number}` as opposed to `[]object`
- BREAKING: Changed the `/jobs` endpoint to return only jobs that belong to the user whose id
  is in the `x-mss-user-is` header.
- BREAKING: Changed the return type of the `/jobs` GET endpoint to be the job in JSON as opposed to `{"message": object}`
- BREAKING: Removed the `/jobs/{job_id}/status` endpoint.
- BREAKING: Removed the `/jobs/{job_id}/result` endpoint.
- BREAKING: Changed the return type of the `/jobs` DELETE endpoint to `{"status": "success", "detail": string}`
  as opposed to `{"message": string}`
- BREAKING: Changed the return type of the `/jobs/{job_id}/cancel` POST endpoint
  to `{"status": "success", "detail": string}` as opposed to nothing
- BREAKING: Changed the return type of the `/logfiles/{logfile_id}` GET endpoint when an error
  occurs to return an error status code with `{"detail": string}` JSON response.
- BREAKING: Changed the names of the workers/queues used to `{PREFIX}_general`, `{PREFIX}_preprocessing`, `{PREFIX}_normal_execution`,
  `{PREFIX}_booked_execution`, `{PREFIX}_postprocessing`

### Fixed

- Fix bcrypt 5.0.0 ValueError 'password cannot be longer than 72 bytes, truncate manually if necessary (e.g. my_password[:72])'

## [2025.06.2] - 2025-06-17

- No change

## [2025.06.1] - 2025-06-17

- No change

## [2025.06.0] - 2025-06-16

### Added

- Add a simpler JSON document based store in redis

### Changed

- Use memory slot size from qobj in discriminate_results in quantum_job
- Changed source of lda parameters to backend's redis store. Originally they were retrieved from MSS.
- Added proper HTTP status codes for failed REST API requests
  - InvalidJobIdInUploadedFileError results in a 400 HTTP response (originally was 200)
  - ItemNotFoundError results in a 404 HTTP response (originally was 200)
  - JobAlreadyCancelled results in a 406 HTTP response (originally was 500)
- BREAKING: Change endpoint `/v2/static-properties` to `/static-properties`
- BREAKING: Change endpoint `/v2/dynamic-properties` to `/dynamic-properties`
- Rename the `properties` library to `device_parameters`
- Upgraded to python 3.12
- Removed the deprecated `qiskit-ibmq-providers` dependency, moving its code into our lib folder
- Moved from requirements.txt to pyproject.toml setup
- Bumped up the version of fastapi to the latest (>=0.115.12)
- Added validation of job files when uploading jobs to `/jobs`

## [2025.03.2] - 2025-03-19

### Changed

- Remove stale fixtures

### Fixed

- Fixed JSONDecodeError when application is run in systemd

## [2025.03.1] - 2025-03-18

### Changed

No change

## [2025.03.0] - 2025-03-18

### Changed

- Removed the storage-file internal lib
- Limited pyarrow to versions '18.0.0' and below for macOS
- Decouple data from algorithms in storage file
- Decouple native job run from executor instance
- Remove debug prints of qobj when running jobs
- Rename the `run_experiment` and `run` methods of the `QuantumEexcutor` class to `_run_native`, `run`
- Clean up qobj-to-quantify compilation
- Removed `Program`
- Removed the `dag` property of the `NativeExperiment` class
- Enchanced the `Channel` class to track all instructions attached to it
- Added the 'to_operation' method on the `BaseInstruction` of quantify, removing the long if-conditional `QauntifyExperiment.schedule_operation` method that was originally generating Operator's
- Replaced the looping of the DAG with the looping of the instructions on each channel
- Created the `ChannelRegistry` dict-like class to track the state of all channels attached to an experiment
- Deleted `rot_left` and `ceil4` utility functions and other unused utility functions
- Split `FreqInstruction` class to `SetFreqInstruction` and `ShiftFreqInstruction`
- Split `PhaseInstruction` class to `SetPhaseInstruction` and `ShiftPhaseInstruction`
- Added the `QBLOX_TIMEGRID_INTERVAL` constant
- Moved the `Instruction` class in the `quantum_executor/base` folder to `quantum_executor/quantify` folder, renaming it to `BaseInstruction`
- Removed the `channels` property from the `NativeExperiment` class
- Added the `channel_registry` property on the `QauntifyExperiment` class
- Moved the `Channel` definition from `utils` to the `quantum_executor/quantify` folder
- Removed `retworkx` from the requirements.txt
- Updated quantify-scheduler, quantify-core and qblox-instruments and pydantic versions
- BREAKING CHANGE: Split cluster configurations into `quantify-config.json` and `quantify-metadata.json`
- BREAKING CHANGE: Added a new configuration file `calibration.seed.toml` for seeding the database with calibration data
- Enhanced the `QuantifySchedule` conversion to use parametric schedules and new portclock convention

## [2024.12.2] - 2024-12-23

### Changed

- Changed the apt installation step in Dockerfile to remove `/var/lib/apt/lists/*` after completion
- Made removal of keys in `start_backend.sh` optional

### Fixed

- Fixed docker error ModuleNotFoundError: No module named 'setuptools.command.build'

## [2024.12.1] - 2024-12-20

### Added

- Added Dockerfile.
- Added instructions how to run with docker.
- Added instructions how to run the qiskit_pulse_2q simulator in the configuration docs.

### Changed

- Changed `start_backend.sh` script to use redis connection obtained from the environment.
- Changed `start_backend.sh` script to update the exported environment variables after reading from the `ENV_FILE`.
- Updated Github action to deploy built multiplatform image to docker hub as something like `tergite/qrace-backend`
- Removed some redundant libraries in the `requirements.txt` file.
- Removed some outdated docs.

## [2024.12.0] - 2024-12-13

### Added

- Added redis connection environment variables
- Added GitLab CI configuration
- Added storing of Qobj header data in the logfiles of the quantum jobs
- Qiskit dynamics simulator backend with two-qubit CZ gate ("qiskit_pulse_2q")
- Added CouplerProps to Backend Configurations
- Added the `coupling_dict` to the `backend_config.toml`
- Added `Dockerfile` and `.dockerignore`

### Fixed

- Fixed httpx version to 0.27.2 as 0.28.0 removes many deprecations that we were still dependent on in FastAPI testClient

### Changed

- Removed the `coupling_map` from the `backend_config.toml` as it is generated on-the-fly from the `coupling_dict`.

## [2024.09.1] - 2024-09-24

### Added

### Changed

### Fixed

- Fixed 'KeyError' when no units are not passed in the backend_config file
- Fixed "...bin/conda/activate: Not a directory" error when starting as systemd service
- Fixed silent error where calibrations are not sent to MSS on executor initialization
- Fixed "TypeError: Object of type datetime is not JSON serializable" when sending calibration data to MSS
- Fixed 'SyntaxWarning: 'is not' with a literal' when initializing backend

## [2024.09.0] - 2024-09-16

### Added

- The `QuantumExecutor` as abstract class to implement a backend
- `EXECUTOR_TYPE` keyword in the .env variables to select the backend
- Qiskit dynamics simulator backend with one qubit ("qiskit_pulse_1q")
- Added the initialization of the redis store with configuration picked from the `backend_config.toml` file
  when the execution worker starts
- Added an initial request to update the backend information in MSS
  when the execution worker starts

### Changed

- BREAKING CHANGE: `EXECUTOR_DATA_DIRNAME` definition in the .env variables instead of `general.data_dir` in `executor-config.yml`
- BREAKING CHANGE: Removed the whole `general` section in the `executor-config.yml`
- BREAKING CHANGE: Renamed `executor-config.yml` to `quantify-config.yml`
- Removed the old config files that were used for setting up automatic calibration
- Removed the script that loaded automatic calibration configurations at the start
- Moved the `backend_config.toml` file from `/configs` folder
- Moved the `properties` service to the `libs` folder
- Moved the `storage`, `date_time`, `representation` and `logging` utils to the `properties` lib
- Removed the `scripts` folder
- Removed the `archive` folder

### Fixed

- Fixed the reporting to MSS of errors in jobs during post-processing

## [2024.04.0] - 2024-05-28

This is part of the tergite release v2024.04 which merges the tergite stack into three clear parts: front, back, client/sdks

### Added

- Added storage_file lib (formerly tergite-quantify-connector-storagefile)
- Added `quantum_executor` service (formerly tergite-quantify-connector)
- Added the `executor-config.yml` and its python-based validators
- Added a simulator for one transmon qubit `qiskit_pulse_1q`

### Changed

- Changed the way discriminators are loaded to load from the database
- BREAKING_CHANGE: Removed hard-coded discriminators
- BREAKING_CHANGE: Removed official support for Python 3.8; Official support is now >=3.9
- BREAKING_CHANGE: Removed Labber support
- Replaced tergite-quantify-connector-storagefile package with an internal storage_file lib
- Moved unused files to `archive` folder
- BREAKING_CHANGE: Removed calibration and two state discrimination source code
- BREAKING_CHANGE: Replaced tergite-quantify-connector-storagefile package with an internal storage_file lib
- BREAKING_CHANGE: Merged tergite-quantify-connector into qrace-backend and renamed its service to `quantum_executor`
- BREAKING_CHANGE: Changed configuration of hardware to use `executor-config.yml` file with proper validations on loading
- BREAKING_CHANGE: Removed support for `Pulsar`, or any other instrument drivers other than `Cluster`  
  The old implementation wrongfully assumed that all these drivers have the same signature i.e. `driver(name: str, identifier: str | None)`  
  yet `SpiRack(name: str, address: str, baud_rate: int = 9600, timeout: float = 1, is_dummy: bool = False,)`,  
  `Pulsar(name: str, identifier: Optional[str] = None, port: Optional[int] = None, debug: Optional[int] = None, dummy_type: Optional[PulsarType] = None,)`  
  `Cluster(name: str, identifier: Optional[str] = None, port: Optional[int] = None, debug: Optional[int] = None, dummy_type: Optional[PulsarType] = None)` are all different.
- BREAKING_CHANGE: We got rid of quantify connector’s redundant reset() method.
- BREAKING_CHANGE: Changed backend name used when querying MSS for backend properties to be equal to `settings.DEFAULT_PREFIX`

### Fixed

- Fixed duplicate job uploads to respond with HTTP 409

## [2024.02.0] - 2024-03-19

This is part of the tergite release v2024.02 that introduces authentication, authorization and accounting

### Added

- Authenticated and authorized requests to/from clients including
  [MSS](https://github.com/tergite/tergite-mss) and the general internet.
- Tracking of execution time of jobs

### Changed

### Fixed

### Contributors

- Martin Ahindura

## [2023.12.0] - 2024-03-11

This is part of the tergite release v2023.12.0 that is the last to support [Labber](https://www.keysight.com/us/en/products/software/application-sw/labber-software.html).
Labber is being deprecated.

### Added

- Initial release of the qrace-backend server
- Support for [Labber](https://www.keysight.com/us/en/products/software/application-sw/labber-software.html)
- Support for [quantify-core](https://quantify-os.org/docs/quantify-core)

### Changed

### Fixed

### Contributors

- Miroslav Dobsicek
- Abdullah-al Amin
- Stefan Hill
- Axel Andersson
- David Wahlstedt
- Fabian Forslund
- Nicklas Botö
