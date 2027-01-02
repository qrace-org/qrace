# Changelog

All notable changes to qrace are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions are `{year}.{month}.{patch}`. An entry starts with the component it is about.

## [Unreleased]

## [2027.1.9] - 2027-01-02

### Added

- **qrace-control** in Rust: `qblox::get_pulse_samples` gives the samples that a pulse of a timed schedule plays.
- **qrace-sdk**: the language server draws the circuit of a program, or says why there is none, at the request `qrace/draw`.
- **qrace-sdk** in Rust: `evaluator::evaluate_briefly` evaluates a program for a number of steps at most.
- **qrace-tuner** in all ten languages: `limits` of a session, and a program or a current beyond one fails its node before it
  is played or set. In Rust, a `SessionConfig` that is written out needs `limits: None` to hold nothing back, as before.

### Fixed

- **qrace-sdk**: a `barrier` or a `delay` on very many qubits no longer takes seconds, in which an editor waited too.

## [2027.1.8] - 2027-01-02

### Fixed

- **qrace-control**: a program includes files at most 100 times together. Twenty short files that each include the next one twice
  took many seconds, and a few more would never have ended.

## [2027.1.7] - 2027-01-02

### Added

- **qrace-sdk**: `qrace lsp` serves an editor: it finds the mistakes in an OpenQASM 3 program, finishes words, shows how a name is
  declared, renames it, and formats.
- **qrace-sdk** in Rust: `evaluator::find_mistakes` gives the statements that a run would refuse, and not the first alone.
- **qrace-control** in Rust: `qasm::parse_partly` reads the statements that parse, and says what is wrong with each of the others.
- **qrace-control** in Rust: `to_string` writes a type of a syntax tree.
- JavaScript: `@qrace/language-server` is that server in WebAssembly, for an editor in a page.
- **qrace-control** and **qrace-sdk** in Rust compile to WebAssembly, without the serial port of an SPI rack and without `Provider`.
  Simulations there take a `seed`, as those without one may repeat.

### Fixed

- **qrace-sdk**: a `for` over bits is refused as what is not evaluated yet, and no longer as a mistake.
- **qrace-sdk**: the documentation named a function `pow(a, b)`, which OpenQASM 3 programs cannot call: the word is that of the
  modifier. `a ** b` is the power.

## [2027.1.6] - 2027-01-02

### Added

- **qrace-sdk** in Python, R, Ruby, Go, C++ and JavaScript: a Jupyter notebook shows a circuit as SVG, that of JavaScript in Deno.
  It showed the name of the object, or the drawing as text.

## [2027.1.5] - 2027-01-01

### Added

- Dart: the packages work in Flutter apps for macOS on Apple silicon. There they did not find their libraries.

### Changed

- Go and Swift: each example in qrace-go and qrace-swift has a test beside it, which runs it. In Swift only two were run, and in Go
  four were only compiled.

## [2027.1.4] - 2027-01-01

### Added

- Go and Swift: [qrace-go](https://github.com/qrace-org/qrace-go) and [qrace-swift](https://github.com/qrace-org/qrace-swift) have
  a changelog, the documentation, examples and tests of their own. Each was only the code and a README.

### Changed

- Go: **qrace-sdk** is imported as `qrace "github.com/qrace-org/qrace-go/sdk"`, beside `control` and `tuner`, where it was the root
  of the module. Nothing else in a program changes.

### Fixed

- **qrace-control**: the twin no longer plays the mixer corrections of a sequencer. In 2027.1.3 they put a second sideband out,
  which made a calibration take several times as long and moved what was read.
- **qrace-tuner**: the NOTICE of every package names tergite-tuner, tergite-autocalibration and quantify-core, whose code it is
  partly a port of, with their authors and licences. It left them out.

## [2027.1.3] - 2027-01-01

### Added

- R: the packages run on macOS too, on Apple silicon.
- **qrace-control** sets the current of a coupler by its name, from the `spi_config.toml` that says its DAC, its ramp and
  its limit: `add_couplers`, `set_coupler_current` and `get_coupler_current` of an SPI rack.
- **qrace-sdk** evaluates an alias (`let`) that joins bits a block declares with bits declared outside every block. It was
  refused.
- **qrace-sdk** evaluates a gate with a duration, `x[40ns] q;`, as the gate without it. It was refused.
- **qrace-sdk** folds an SVG drawing of a circuit to the `width` of a page, where it folded by its columns alone.
- **qrace-sdk** compares up to 4 runs in one histogram, by `draw_histogram_of_runs_svg`, and a histogram has probabilities in
  place of counts if it `should_show_probabilities`.
- **qrace-sdk**: the help of the `qrace` command starts with the logo.
- **qrace-sdk**: `qrace tuner` calibrates a chip, or a twin of it, from a terminal. It is stopped with Ctrl+C and goes on with `--resume`.

### Changed

- Dart: the packages need Dart 3.10, and give `dart build`, and Flutter on Linux, their libraries, which had to be copied beside
  a compiled program. `dart compile exe` refuses such packages: use `dart build cli`.
- **qrace-control**: the twin plays the mixer corrections of a sequencer, and the offsets of a baseband module's outputs reach
  cables and park couplers. `Link::start_run` takes the outputs of the run.
- **qrace-sdk** draws a gate in SVG in the colour of its kind, and a delay in grey. Every gate was blue.
- **qrace-tuner**: `cz_parametrization` searches its currents as it does its frequencies, so a broad sweep takes half to a
  third of the time. `search = "grid"` still measures them all.
- **qrace-tuner**: `qubit_spectroscopy_vs_current` follows each qubit as the coupler pulls it, so `coupler_dc_spectroscopy`
  finds the curve of more couplers. Its dataset is NaN at the frequencies that a current did not measure.
- **qrace-tuner** in Rust: `SpiConfig` and `SpiDac` are those of `qrace_control::spirack`, read by `parse_spi_config` and
  `read_spi_config`. The other languages read them as before.

### Fixed

- Rust: `qrace-control`, `qrace-twin` and `qrace-tuner` have a README on crates.io, and that of `qrace` has an example.
- **qrace-tuner** writes into `results.json` at once that the qubits of a coupler parked elsewhere are to be calibrated again.
  A session that went on from a tune stopped right then took them as calibrated.

## [2027.1.2] - 2027-01-01

The same code as 2027.1.1, under a new number.

## [2027.1.1] - 2027-01-01

### Added

- **qrace-control** stops a run while another thread waits for it, by `stop_run` of a cluster, and by Ctrl-C in Python, Ruby and R.
- **qrace-control** in C++, Java and R reads what a program declares, by `inspect_program` (`inspectProgram` in Java), as JSON.
- **qrace-control** in R stops the ramp of an SPI rack by Ctrl+C. One that had begun could not be stopped.
- **qrace-control** says of each calibration of a converted program which frames it uses, also those that it only waits on.

### Changed

- **qrace-sdk**, **qrace-control** and **qrace-tuner** in Go: every call that reaches a server or an instrument takes a
  `context.Context` first, and ends once it is done. It takes the place of `StopRamp` of a rack and `Stop` of a tuner's session.

### Fixed

- **qrace-sdk** downloads what a job measured once. Every language downloaded it twice, and again for each `status()` afterwards.
- **qrace-sdk** gives up on a download when nothing has come for 30 seconds, and no longer when all of it takes more than 5 minutes.
- **qrace-control** says that a name in a `delay` or a `barrier` of a calibration is neither a frame nor a qubit. It said that no
  qubit of the name was declared.

## [2027.1.0] - 2027-01-01

The first release, 2027.1.0. Its candidates up to rc.5 had the servers `qrace-backend` and `qrace-cloud` too, which are now the
application [qrace-cloud](https://github.com/qrace-org/qrace-cloud).

### Added

- **qrace-sdk** builds circuits with Qiskit's names, reads and writes OpenQASM 3, reads OpenQASM 2, and draws circuits as
  text, SVG or LaTeX.
- **qrace-sdk** simulates circuits exactly or with noise, computes states, observables and gradients, and has ready-made
  circuits for search, phase estimation and arithmetic.
- **qrace-sdk** fits a circuit to a device and sends it to a backend as a job, with a token of a `qrace-cloud` or with a key
  that a `qrace-runner` knows.
- **qrace-sdk** lists one's projects of a `qrace-cloud` with the time left, asks for more of it, books chips, and runs a job on the
  time of a project that it names.
- **qrace-sdk** gives a job's counts, the bits of each shot, points in the IQ plane or the raw signal, by Qiskit's
  measurement levels, and saves and reads all that the backend kept of the job.
- **qrace-control** compiles OpenQASM 3 with OpenPulse for Qblox clusters, runs it and works out its outputs, and sets the
  currents and voltages of Qblox SPI racks.
- **qrace-control**: `qrace-twin` is a digital twin of the Qblox instruments, the wiring and the chip, so that all of qrace runs
  without hardware. `qrace-instruments-emulator` runs a cluster or an SPI rack of it alone, without a chip.
- **qrace-tuner** calibrates qubits, readout and couplers up to a CZ gate, from rough values, and writes the seed file that
  `qrace-runner` starts from.
- **qrace-sdk** says in the message of a refused job which circuit is at fault, and in which line and column.
- **qrace-control** says in which line and column of a program that it compiles a gate is on two qubits that the device does not join.
- All libraries work in Python, JavaScript and TypeScript, Java, C#, C++, Go, R, Swift, Dart, Ruby, Rust and C, with
  [the same capabilities](./docs/src/languages.md).
- The command `qrace` draws, runs, fits and formats circuits, with help, a manual and completions for bash, zsh and fish.
- Python: `pip install "qrace[all]"` installs everything, and `qrace[control]` and `qrace[tuner]` a part.
- Rust: the crate `qrace` is the SDK, and its features `control`, `twin` and `tuner` add the other libraries. `qrace-control`,
  `qrace-twin` and `qrace-tuner` are also crates of their own.
- Go: `go get github.com/qrace-org/qrace-go` fetches all components, as one module.
- [Packages of every language](./docs/src/installing.md), for Linux with glibc 2.34 or later on x86_64 and arm64, and for
  macOS on Apple silicon (R: Linux only).
