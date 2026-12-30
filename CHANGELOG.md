# Changelog

All notable changes to qrace are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions are `{year}.{month}.{patch}`. An entry starts with the component it is about.

## [Unreleased]

The first release, 2027.1.0.

### Added

- **qrace-sdk** builds circuits with Qiskit's names, reads and writes OpenQASM 3, reads OpenQASM 2, and draws circuits as
  text, SVG or LaTeX.
- **qrace-sdk** simulates circuits exactly or with noise, computes states, observables and gradients, and has ready-made
  circuits for search, phase estimation and arithmetic.
- **qrace-sdk** fits a circuit to a device and sends it to a backend as a job, with a token of tergite-frontend or with a
  key of one's own.
- **qrace-sdk** gives a job's counts, the bits of each shot, points in the IQ plane or the raw signal, by Qiskit's
  measurement levels, and saves and reads all that the backend kept of the job.
- **qrace-control** compiles OpenQASM 3 with OpenPulse for Qblox clusters, runs it and works out its outputs, and sets the
  currents and voltages of Qblox SPI racks.
- **qrace-control**: `qrace-twin` simulates a chip behind emulated instruments, so that all of qrace runs without hardware.
- **qrace-tuner** calibrates qubits, readout and couplers up to a CZ gate, from rough values, and writes the seed file that
  `qrace-backend` starts from.
- **qrace-backend** runs jobs on one or more devices with bookings, a queue and recalibration on a schedule or by recipe,
  for tergite-frontend or for clients with registered keys.
- **qrace-backend** runs jobs at `meas_level` 0, 1 and 2, and keeps all that a job measured in a `.npz` file, which numpy
  opens.
- **qrace-backend** says what is wrong with circuits before there is a job of them, at `POST /jobs/check`.
- **qrace-cloud** puts many chips behind one interface on the internet, for people who sign in with their organization: with
  projects, time on the chips, bookings, requests and notices, over a documented HTTP API. The backends connect to it, and open
  no port.
- **qrace-sdk** says in the message of a refused job which circuit is at fault, and in which line and column.
- **qrace-control** says in which line and column of a program that it compiles a gate is on two qubits that the device does not join.
- **qrace-backend** gives the line and the column of an unknown gate, wrong parameters, a wrong qubit or an uncoupled pair, and
  not of faults of syntax alone.
- **qrace-cloud** says which of one's circuits a chip would not run, in which line and why, before there is a job of them.
- **qrace-cloud** leads someone whose sign-in failed back to the sign-in page, with the reason, if it serves web pages.
- **qrace-cloud** tells the open pages of a project's members when its name, its time or its members change.
- **qrace-cloud** says in the list of jobs how many circuits and shots each has, and the name of its first circuit.
- **qrace-cloud** says of each chip how many jobs wait for it.
- **qrace-cloud** tells open pages when a booking is made or cancelled, and lists the booking that is running now among those
  from now on.
- **qrace-cloud**: `qrace cloud sign-in` prints an address that signs a browser in without a provider, for trying the pages on
  one's own computer.
- **qrace-cloud** tells whoever has the id of a project its name, so that they see what they ask to join.
- **qrace-cloud** tells the longest life of a token at `/api/v1/token-rules`, before one is asked for.
- **qrace-cloud** describes `qubit_ids` and the values of a calibration in its OpenAPI description.
- **qrace-cloud** takes jobs only for chips that are online, and says of another that it is not available now.
- All libraries work in Python, JavaScript and TypeScript, Java, C#, C++, Go, R, Swift, Dart, Ruby, Rust and C, with
  [the same capabilities](./docs/src/languages.md).
- The command `qrace` draws, runs and formats circuits and starts the other components, with help, a manual and
  completions for bash, zsh and fish.
- Python: `pip install "qrace[all]"` installs everything, and `qrace[control]`, `qrace[tuner]`, `qrace[backend]` and
  `qrace[cloud]` a part.
- Rust: the crate `qrace` has everything, with the features `control`, `twin` and `tuner` for more than circuits. `qrace-control`,
  `qrace-twin` and `qrace-tuner` are also crates of their own.
- Go: `go get github.com/qrace-org/qrace-go` fetches all components, as one module.
- [Packages of every language](./docs/src/installing.md), and installers of `qrace-backend` and `qrace-cloud`, for Linux with glibc 2.34 or
  later on x86_64 and arm64, and for macOS on Apple silicon (R: Linux only).
