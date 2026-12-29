# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions are
`{year}.{month}.{patch}`.

## [Unreleased]

### Added

- A device state is written as the seed file that qrace-backend starts from, `to_calibration_seed()`, in every language.
- A minimal quantum backend in ten languages, in `examples/minimal-backend`: it calibrates a chip to a
  CZ, and runs OpenQASM 3 programs sent to it over HTTP.
- A package for C++, headers for C++17 over the C ABI, tested on the twin of qrace-control's own package.
- A gem for Ruby 3.2 or later.
- A package for Dart 3.8 or later, whose calls leave the event loop free.
- A package for Swift 6, whose calls hold up no other task.
- A package for R 4.3 or later, on Linux.
- A package for JavaScript and TypeScript, in Node 22 or later.
- A package for C#, in .NET 8 or later.
- A package for Java 22 or later.
- `AGENTS.md` for coding agents, and the layout rules in `CONTRIBUTING.md`: where each kind of code goes.
- Readable-code rules in `CONTRIBUTING.md`.
- Snapshots of what the nodes calibrate on each test chip, which the tune and CZ tests check, and a performance
  suite run by hand that fails if a measure is more than a tenth worse than its baseline:
  `cargo test --release -p qrace-tuner --test performance -- --ignored --nocapture`.

### Changed

- The crates are grouped by what they are for: the C ABI in `crates/interface/c`, the tuner in
  `crates/tuner` and the fitting layer in `crates/libs/fit`. Their names are unchanged.
- The design and the roadmap moved from the repository root to `docs/src/design.md` and
  `docs/src/roadmap.md`.
- The two-qubit Clifford group is also reached as `clifford::two_qubit`, beside the one-qubit group;
  `two_qubit_clifford` stays.
- CI runs the tests in three jobs side by side, `parking.rs`, `searches.rs` and the rest, with
  `scripts/test.sh`: on one runner of few cores they took over the hour a job may run.
- qrace-control at 0f17fad, which places `stretch` outside a `box` and reads `get_phase` after device gates
  when it compiles, arms a cluster without starting it, and whose twin folds shots whose drive lines'
  phases differ.
- qrace-control at e720042, which says what a program is refused for in typed details, lets a device
  configuration say how a program's gates and frames run, lists what a program declares, and bounds how
  deep a program nests and how long converting it takes. Its generator writes the wrappers of other languages.
- qrace-control at 78cc79b, whose packages in all languages build schedules, run sequencers and drive SPI racks. In
  JavaScript, as many calls that wait run at once as there are processors, at least four, whatever
  `UV_THREADPOOL_SIZE` says.
- The C ABI's session is opened with a handle, `qrace_tuner_session_config_new` and a function for each option, in place
  of the struct `QraceTunerSessionConfig`: a field added to it broke the programs built before.
- A tune in the C ABI is gone through event by event, with `qrace_tuner_start_tune` or `qrace_tuner_start_nodes` and
  `qrace_tuner_tune_advance`, in place of the callback of `qrace_tuner_tune` and `qrace_tuner_run_nodes`, which many
  languages cannot give.
- A call on a session that is in a tune is refused in the C ABI, where it waited for the tune: the caller of the tune
  would have waited for itself.
- `qrace_tuner_run_get_fits` and `qrace_tuner_run_get_dataset` give handles that the caller frees and that may outlive the
  run; `QraceTunerOutcome` has no `fits`.

### Fixed

- An SPI rack's serial port is free again once a session is closed. On Linux it stayed in use for as long as another
  program had it open, as the emulated rack does.
- `bindings/r`: the package names nobody but its authors. It had the login name of whoever built it.
- `bindings/cpp`, `bindings/dart`, `bindings/swift`: the archive of the package names no user or group, and one packed on
  macOS has the files of the package alone. It had the login name of whoever built it, and a file `._name` beside each.

## [2026.12.0] - 2026-12-22

### Added

- Releases: a `v*` tag publishes the Python wheel and the C libraries as a GitLab release, and on GitHub as a
  GitHub release with macOS builds too.
- A coupler's `cz_mixer_frequency`, for a flux line on an RF output that a mixer brings down, as on Tergite's
  chips: its CZ's frame plays at that less the frequency the coupler sees.
- Datasets: variables over named axes, read and written as a `.npy` file for each with a `dataset.json`.
- Least squares as lmfit's `leastsq`, with bounds and each parameter's error, restarted until the
  chi-square stops falling.
- The analysis of `resonator_spectroscopy`: the hanger model fitted to each qubit's S21, and the dip's
  frequency. On tergite-tuner's recorded datasets it finds the frequencies tergite-tuner found. A fit that
  does not know the dip, such as one of a sweep with no dip, fails, and stores nothing.
- The documentation site, published per version.
- A session: it runs `resonator_spectroscopy` through qrace-control on every qubit together, analyses what was
  measured, and stores each qubit's readout frequency, or marks it not calibrated.
- tergite-tuner's device and node configurations, checked before anything runs, the device state as
  tergite-tuner's `results.json`, and a run's folder.
- The device file: the device state as OpenPulse, which a node's program includes.
- `qubit_01_spectroscopy`, `rabi_oscillations` and `ramsey_correction`, the models of a cosine and of one
  that decays, and the gates of a qubit's drive in the device file.
- `Session::tune`: a node and the nodes it depends on, for each qubit not yet calibrated for them.
- Three test chips of the twin, one of them as tergite-tuner's configurations describe its chip.
- `t1`, `t2` and `t2_echo`, and the model of an exponential decay. `t2` drives off the qubit, so that its
  fringes oscillate, and it and `t2_echo` sweep from the T1 found and run one qubit at a time.
- The C ABI, `qrace-tuner-ffi`: a session opened from JSON, a tune that reports each node as it starts and
  ends and that another thread can stop, one node's run, the analysis of a recorded dataset, the results,
  and the device file, which a program includes to run the calibrated gates through qrace-control.
- `motzoi_parameter`, `n_rabi_oscillations` and `all_xy`, and the device file's `y`, `y90`, `rxy` and
  `rxy_motzoi` gates. The first two measure the readouts against the ground state, which a row of no
  pulses gives, where tergite-tuner takes the least magnitude.
- `resonator_spectroscopy_1`.
- Outer sweeps, a program compiled and run once for each point, and `qubit_bring_up_spectroscopy`, whose
  amplitudes are one. An outer sweep may set a field of the device file for its runs, as `punchout` sets
  the readout's amplitude.
- `Graph`: a caller's own nodes, and changes to what a node runs after, by `Session::open_with` or the
  session configuration's `depends_on`.
- A test chip whose qubits are named neither `q` and a number nor in the order of their names.
- `discriminant`: the linear discriminant of two states' single shots, as scikit-learn's, checked against
  its on the same shots.
- `ro_frequency_two_state_optimization` and `ro_amplitude_two_state_optimization`, and a node that keeps
  each shot. Once they have calibrated a qubit, the caller's device file measures it as a bit.
- The transition from 1 to 2: `qubit_12_spectroscopy`, `rabi_oscillations_12`, `ramsey_correction_12`,
  `motzoi_12_parameter`, `n_rabi_12_oscillations` and `resonator_spectroscopy_2`, and its gates in the
  device file. A node may have its device file read one field from another, as these read out at
  `readout_1`.
- `ro_frequency_three_state_optimization`, `ro_amplitude_three_state_optimization` and
  `three_state_discrimination`, and `discriminant::fit_three`, scikit-learn's discriminant of three states,
  with its boundaries as tergite-tuner stores them.
- `randomized_benchmarking`, standard and interleaved with `interleave_gate`, and `purity_benchmarking`,
  over the Clifford group on one qubit, `clifford`. Each sequence is a run, so a QCM_RF's instructions limit
  one sequence and not a seed's; a decay whose `p` is not known to within `1 - p`, as of sequences too
  short for it, fails. A node may give its program inputs of its own for each run, `get_inputs`, and keep
  values of the device state in its dataset, `keeps_fields`.
- A decay per step, `A p^m + B`, fitted from several first guesses of `p`: `fit_power_decay_from`.
- Couplers: a session's `couplers`, tergite-tuner's `spi_config.toml` and the SPI rack, and nodes whose
  element is a coupler, each measuring its control and target qubit at each of its currents. The currents
  ramp through qrace-control and are put back after the node, an error or a stop; couplers that share a qubit
  run in rounds, where tergite-tuner refuses them. A node may store a list.
- `resonator_spectroscopy_vs_current`, `coupler_anticrossing` and `qubit_spectroscopy_vs_current`. A
  qubit's crossing is where its peak changes side, where tergite-tuner's fixed 2 MHz jump misses a weakly
  coupled coupler's, and a qubit lost from the span to an end of the sweep with none found fails.
- Couplers on two test chips: a strongly coupled pair, and a chain whose couplers share a qubit.
- A CZ: a coupler's flux port and CZ frame in the device file, with `set_cz_frequency`, `cz_pulse` and,
  once calibrated, `cz`, which turns each qubit's frame by its local phase. `cz_parametrization`,
  `cz_chevron`, `cz_calibration`, `cz_local_phases` and `cz_rb`, as tergite-tuner's; the path through |20>
  or |02> is read from the data, and `cz_rb` takes the pair's shots together.
- The two-qubit Clifford group, 11,520 elements as PycQED's, and its sequences for benchmarking.
- `open` ramps each coupler to its `parking_current`, and `Session::get_device_file` has the couplers' gates.
- The Python wrapper, with PyO3, and the Go wrapper, with cgo, as qrace-control's: a session, its runs and the
  twin, with datasets as numpy arrays and Go slices and fits as each language's values. Each has an example
  that tunes a qubit on the twin.
- The Python and Go wrappers' tests find a coupler's crossings on the twin.
- Searches that measure a part of a node's grid: the coupler's sweeps of current and
  `cz_parametrization`'s of frequency, by the node configuration's `search` and `coarse_stride`. `coarse`
  measures every 4th point, then every point between two that may hide what the analysis looks for;
  `adaptive` sweeps the currents once with a step that follows the level; `fit` fits the coupler's SQUID
  curve, or the CZ's resonance, to the first points and measures around what it predicts; `grid` is
  tergite-tuner's. A first pass measures at least five points. A search's settings are checked when the session opens. Each
  finds the grid's crossings on the test chips, within half a step; the defaults, `fit` for
  `resonator_spectroscopy_vs_current` and `coarse` for the others, measure 21% to 54% fewer points.
- `qrace_tuner_get_dataset`, the dataset of a node's last run in a session, and `qrace_tuner_read_dataset`, a
  recorded one, as JSON. With the `twin` feature, `qrace_tuner_twin_start`, `qrace_tuner_twin_get_addresses`
  and `qrace_tuner_twin_stop` start qrace-control's twin for a caller with no instrument.
- `coupler_dc_spectroscopy`, tergite-autocalibration's: the coupler's curve, `fmax`, `Ic`, `I0` and
  `offset`, with their errors, fitted through the crossings its spectroscopy nodes stored: a grid of curves,
  each crossing at the resonator's frequency or its qubit's, then least squares. It stores none where the
  best misses a crossing, crosses where the sweep found none, has a rival unlike it, or is known too
  loosely. On the test chips the curves found hold the chips' within twice their errors.
- `cz_parametrization` sweeps the coupler's current, by `current_span` and `current_points` around
  `parking_current`, and stores the current whose best lead holds over its neighbours as `parking_current`,
  and the coupler's frequency there as `coupler_frequency`. From a design value 40 µA off, its broad sweep
  finds a current whose CZ benchmarks on both test chips with a CZ.
- `zz_coupling`, tergite-autocalibration's: the ZZ at the parking current, from the control's Ramsey with the
  target in 0 and in 1 at currents around it. It finds the test chips' ZZ within 2.1%.
- `Session::run_nodes`, `qrace_tuner_run_nodes`, Python's `Session.run_nodes` and Go's `RunNodes`: the nodes
  given, in that order, for every element, whatever they depend on; one that fails a node is not run for
  the nodes after it.
- `coupler_anticrossing` and `qubit_spectroscopy_vs_current` store each qubit's frequency at each current
  where its peak is found, and their step, and `coupler_dc_spectroscopy` runs after
  `qubit_spectroscopy_vs_current`, as tergite-autocalibration's measures the qubits, and fits them with the
  crossings, each in steps of its sweep: the
  coupler's pull on its qubits fixes the curve's current and period, and two crossings its top. Over
  couplers swept over ±3 mA, given exact crossings, it stores 127 curves of 150, against 100 from the
  crossings alone, none wrong.
- `coupler_dc_spectroscopy` fits the asymmetry of the coupler's SQUID, up to its new setting
  `max_asymmetry`, 0.2 by default, and stores it: an asymmetric SQUID fitted as a symmetric one stored a
  period wrong beyond its errors. Its rivals are fitted in full with the crossings alone too, and with the
  pulls it starts from the grid's cell that fits best in full.

### Changed

- Go: `NewHardwareConfig`, `twin.NewChip` and `twin.NewWiring` take a `json.Marshaler`, such as qrace-control's own
  Go values, not any value; `NewDeviceConfig`, `NewNodeConfig`, `NewSPIConfig` and `NewDeviceState` are gone, as
  the documents are read with `Parse...` or `Read...`.
- A qubit that `coupler_anticrossing` or `qubit_spectroscopy_vs_current` loses through to an end of the
  sweep, with no crossing found, no longer fails the coupler: its crossings found and its frequencies are
  stored, as the coupler's pull that `coupler_dc_spectroscopy` fits.
- A resonator's or qubit's crossings gather only jumps one after another, not every jump within 10 steps of
  a group's first, as tergite-tuner's: a coupler of a short period crosses its resonator and its qubit a
  few steps apart near each top, and the merged crossing between them fitted a wrong curve.
- A qubit node measures in groups, one program after another, the qubits that a coupler joins with a
  static ZZ not measured to be within `max_zz`, 10 kHz, or whose transitions are closer than
  `min_detuning`, 30 MHz; a coupler node's rounds keep them apart too. Both are settings of every node.
  tergite-tuner measures every qubit together.
- A node that keeps only each point's mean has the instrument average the repetitions, with qrace-control at
  81dda06: a bin a point, where each shot took one, so its points and shots are no longer held to a
  module's 3,000,000 bins.
- A resonator's fit goes on from where it stops with the phase about the sweep's middle, and keeps the
  lower: `phi_0`, thousands of radians that `phi_v f` takes back, moved with `phi_v` so closely that the fit
  stopped short in a flat valley by a few percent of chi-square, where rounding decided, so a release build
  failed a recorded dip that a debug build passed. On most recorded dips it now ends below lmfit.
- A program is waited for as long as it plays, and the timeout beyond: a sweep that played longer than
  the timeout failed, as `zz_coupling` did on the twin in a release build.
- Qubit peaks spread over fewer than three steps count as no pull: they no longer lower the crossings
  `coupler_dc_spectroscopy` needs.

- A node that stores a new `parking_current` ramps the coupler there, leaves its qubits and the nodes of
  their couplers that measure at a parking current to be calibrated again, and `tune` goes over its nodes
  again from the first. A coupler's node runs only once its qubits are calibrated for every qubit node
  before it.
- The `fit` search goes on as `coarse` after its prediction, so that it finds a crossing the fit missed.
- A node's new `parking_current` beyond its DAC's `max_current` fails the node, and the coupler is not
  ramped there.
- The coupler's analyses read a crossing only between currents with no unmeasured current of the grid between
  them, so that a search's dataset is read as the grid's. A dataset of the whole grid reads as before.
- A coupler node's programs are compiled once a round, not once a measurement.
- A stop does not interrupt a coupler's currents being put back, so that a second stop does not leave a
  coupler biased.
- The C ABI's `started` event names a node's `elements`, qubits or couplers, where it named `qubits`.
- The two- and three-transmon test chips leave out their parked couplers' static ZZ, as the twin plays
  coupled transmons together far slower.
- tergite_v8a gets the coupler Chalmers' papers describe, on a baseband flux line and an SPI rack: its CZ
  tunes at 182 MHz in 376 ns, as the V8a's. two_transmons' coupler gets a flux line too, and sits at 0 A
  0.9 GHz above its qubits.
- qrace-control at 1bbf23d, whose twin folds a program's repetitions once they settle, costs a settled shot a
  third of what it did, and plays a flux pulse and two drives that overlap from their samples' unitaries by
  phase, so that `cz_rb` runs on the twin. The test chips' couplers get a T1 and T2 of 20 µs, so that what leaks into them decays between shots, and
  their `cz_rb` tergite-tuner's 500 shots, to 64 Cliffords, which tergite_v8a's decay needs: the CZ tests
  tune and benchmark both chips' CZs in about 6 minutes.
- qrace-control at 90d0451, whose twin takes a coupler's direct coupling between its qubits. The test chips
  leave it out, as Chalmers' papers give none.
- qrace-control at 6a88382, whose Python, Go and C take its own types, checked once in Rust, whose twin's
  results do not depend on the machine, and whose twin keeps each shot in the state a reading leaves, its
  unread transmons' coherences included; the tests take about as long as at 935ba3d.
- Python, Go and C take the tuner's own types, checked once in Rust, and no text or JSON a caller
  assembles. `DeviceConfig`, `NodeConfig`, `SpiConfig` and `DeviceState` are read from TOML, JSON, a dict
  or a file, and refused there; a session takes them, qrace-control's hardware configuration, and its other
  fields typed. `SessionConfig::from_json` is gone, and `SpiConfig`'s port is the session's `spi_port`.
- The C ABI reads each document into a handle, `qrace_tuner_X_read(text, format, &handle)`, opens a session
  from a `QraceTunerSessionConfig`, names `qrace_tuner_run_nodes`' nodes as an array, and gives a run, its
  fits, its dataset and the device state as handles read through getters that fill C structs and arrays,
  NaN and the infinities as they are. A progress callback gets a `QraceTunerEvent` with the finished node's
  run. The twin's chip and wiring are handles, its options a struct, and its addresses read by getters.
  `qrace_tuner_get_results`, `qrace_tuner_get_dataset`, `qrace_tuner_read_dataset` and
  `qrace_tuner_twin_get_addresses` are gone: `qrace_tuner_get_device_state`, a run's dataset,
  `qrace_tuner_dataset_read` and the twin's getters give what they gave.
- Python's package takes `qrace.control.qblox.HardwareConfig` and depends on qrace-control's Python package, whose
  `qrace.twin.Twin` replaces its own `Twin`. `Session.results` is `Session.device_state`, a
  `DeviceState`; `TunerError.kind`, `Progress.event` and a status are the enums `ErrorKind`, `Event` and
  `Status`. A value of the wrong type is a `TypeError`.
- Go's `Config` takes `DeviceConfig`, `NodeConfig`, `SPIConfig`, `HardwareConfig` and `DeviceState`
  handles, made with `Parse`, `Read` or `New` of a value that marshals to their JSON, such as qrace-control's
  own. `Session.DeviceState` replaces `Results` and `ResultsJSON`, `Progress.Event` is an `Event`, a
  finished node's run comes with its dataset, and `twin.Start` takes a `twin.Chip`, a `twin.Wiring` and
  `ModuleType`s.

### Fixed

- A fit's errors are of its parameters themselves, not of lmfit's change of variables, which has no slope on
  a bound: a resonator's amplitude slope `alpha`, which the data hardly know, ended on its bound so near it,
  depending on the noise, that every error was unknown, and a valid dip failed, as one of the twin's did.
- A Rust `SessionConfig` whose output was an empty path wrote `results.json` where it ran: one is now
  `InvalidInput`.
- A fitted parameter bounded both ways, in the middle of its bounds, had no error: the step of the Jacobian
  the errors come from, relative to its internal value near 0, left a value such as a frequency in GHz
  unchanged. A resonator's dip in 2 then failed after a coupler was parked elsewhere.
- `ramsey_correction` refuses a qubit's frequency fitted at the end of the drive frequencies, whose error,
  through the bound, said nothing.
- The review of prototype 11:
  - Go: a session call from a progress callback while another goroutine closed the session hung. A call
    from the callback is now refused at once, `Close` from it closes the session as the tune returns, and
    a run's dataset is read before another call can come between. A nil `*Session` or `*Twin` is closed.
  - Python: the exception a tune raises has `runs`, those of the nodes that ended before it. An interrupt
    stops a coupler's node before its next current, in `run_node` too. A value `Session.open` or
    `Twin.start` cannot use is a `TunerError`.
  - NaN and the infinities in datasets and fits are kept: Python's arrays cross as their bytes, and the C
    ABI's JSON gives them as strings, which Go reads. A Go dataset read whole was 0 there.
  - A session's output folder that cannot be written is refused when the session opens, not after its
    first node. An empty output and a `start` that is not an object are invalid input.
  - The shared library is named `@rpath/libqrace_tuner_ffi.dylib` on macOS, so a Go program finds it
    by its run path, not by the folder Cargo linked it in.

- `cz_rb` takes `seeds` and `number_of_cliffords` from its coupler's settings, as the other CZ nodes take
  theirs; it took its qubits', so that a coupler's ran tergite-tuner's 7 seeds and lengths up to 64.
- A calibrated `cz` sets its frame's frequency, which a pulse before it could leave elsewhere, and plays on
  either order of its qubits. The device file refuses a CZ frequency of 0 or below or above 500 MHz, and a
  local phase beyond a turn.
- The two-qubit Clifford group's elements are tergite-tuner's, index for index: the CZ is element 4368.
- `cz_calibration` and `cz_local_phases` fail where a Ramsey shows no fringe, where they stored 0, and
  `cz_parametrization` refuses frequencies and amplitudes of 0 or below.
- Coupler nodes: a qubit's jump scales with tergite-tuner's span, not this sweep's steps, so a fine sweep
  finds no false crossings; a resonator with no dip at any current fails; a spectroscopy of two amplitudes
  is `InvalidInput`, not a panic; names starting with `y` are found. Roles that `start` gives are checked at
  `open`, every round's currents before any runs, and a `Stopper` stops `run_node`'s coupler node too. The
  SPI configuration refuses DAC names such as `dac01`, a `max_current` beyond an S4g's 50 mA, and a
  `ramp_max_step` beyond `max_current`.
- A run that does not find a fit removes what an earlier run stored in its field. An input of `get_inputs`
  whose name another takes is `InvalidInput`, and an error of a node's program names its run.
- qrace-control at f58a7bf, whose twin reads out only the transmons a tone probes, where a readout of one qubit
  dephased the others on its feedline, and draws each run anew, where every run of a seeded twin drew the
  same noise.
- The three-state readout fails where its shots are told apart half the time or less, and refuses fewer than
  10 shots of each state; it stores `inv_cm_opt`, 0, as tergite-tuner's.
- `get_sectors` works for shots of any magnitude, and reads a shot that is not finite as 0.
- A node's `reads_from` gives each field once, from a field no entry sets; a DRAG pulse lasts at least 8 ns.
- `ro_amplitude_two_state_optimization` takes the lowest of the amplitudes that tell the states apart best,
  as tergite-tuner, not the highest. `ro_frequency_two_state_optimization` fails on values that are not
  finite or that read the same at every frequency.
- `discriminant` fits shots of any magnitude, and its confusion and fidelity check the states they are given.
- A caller's node whose sweep has no points is `InvalidInput`, not a panic, and one whose sweeps are named as
  a program's other inputs is refused when it is added.
- A dataset whose axes are not the node's sweeps in their order is `InvalidInput`, and an analysis that finds
  a value that is not finite fails.
- `punchout`'s and `qubit_bring_up_spectroscopy`'s amplitudes are one chip's, so the node configuration gives
  them.
- The device file's DRAG pulse is qblox-scheduler's: its sigma an eighth of its length, not a quarter, and
  its beta `rxy:motzoi` times sigma, in seconds, as tergite-tuner's, not `rxy:motzoi` itself.
- `ramsey_correction` fits a cosine to fringes that do not decay over its delays, where a decaying cosine
  gave no errors.
