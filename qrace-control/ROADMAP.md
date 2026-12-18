# Roadmap

What is left to do. Development is a series of prototypes, each more capable than the last. A prototype is
working software: it runs end to end, has automated tests, is shown working, and is tagged, so its documentation
stays available.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. The design the
prototypes grow into is in [DESIGN.md](./DESIGN.md).

## Prototype 1: run a hand-written sequence from Rust

A Rust program connects to an emulated cluster, uploads a hand-written Q1ASM sequence, runs it, and prints what
it acquired.

- The Cargo workspace, the licence header every source file copies, and CI running `cargo fmt`, `cargo clippy`
  and `cargo test`.
- A cluster emulator that speaks SCPI over a socket.
- The transport: connect, identify, refuse an instrument it does not support, read the error queue.
- Upload a sequence; arm, start, stop, and read the sequencer status; fetch acquisitions.
- An example program that does all of the above.
- The same tests run against qblox-instruments' own dummy cluster, put behind a socket.

## Prototype 2: the same from Python and Go

A Python script and a Go program each do what the Rust program of prototype 1 does.

- The C ABI for the transport, with its generated header.
- The Python wrapper.
- The Go wrapper.

## Prototype 3: compile pulses for one qubit

A timed schedule of pulses and one acquisition on a single qubit is compiled into Qblox instructions and run.

- The timed schedule, with the pulses and acquisition a single-qubit experiment needs.
- Read the hardware configuration, as JSON and as YAML.
- Compile for one control module and one readout module.
- Set module and sequencer parameters over the transport.
- The compiled instructions match `qblox-scheduler`'s for the same schedules.

## Prototype 4: gates on one qubit

A schedule of `Rxy`, `Rz`, `Measure` and `Reset` on one qubit is run, given a device configuration.

- The schedule, with gate-level and pulse-level operations.
- Read the device configuration, as JSON and as YAML.
- Compile a schedule into a timed schedule, pass by pass, with the transmon element's gates.
- Return results per acquisition label, as IQ values or thresholded bits.
- The timed schedules match `qblox-scheduler`'s.

## Prototype 5: OpenQASM 3 for one qubit

A gate-level OpenQASM 3 program on one qubit is run and its bits returned.

- A lexer and hand-written parser for declarations, gates, `measure`, `reset`, `delay` and `barrier`.
- Syntax errors that say where they are.
- Convert a syntax tree to a schedule, decomposing gates outside the gate library.
- The syntax trees match the Python reference's on its own test programs.

## Prototype 6: set an SPI rack

A program in Rust, Python or Go sets and reads back a current and a voltage on an emulated SPI rack.

- An SPI rack emulator that speaks over a serial port.
- The SPI rack transport: set and read currents on S4g and voltages on D5a modules.
- The C ABI and both wrappers for it.

## Prototype 7: two qubits

A two-qubit OpenQASM 3 program with `CZ` is run, with the flux bias set on an SPI rack.

- Edges in the device configuration, `CZ` and `CNOT`, and the flux port.
- Several modules in one cluster, started together.

## Prototype 8: pulses in the program

An OpenQASM 3 program that has `cal` and `defcal` blocks and gate definitions is run.

- Parse `defcalgrammar`, `cal`, `defcal`, `extern`, and the calls and assignments inside them.
- Convert `cal` and `defcal` bodies to pulse-level operations.
- Use gate definitions when converting gates.

## Prototype 9: real hardware

All of the above runs on a real cluster and SPI rack. This is the first release meant for use.

- The rest of the gate library.
- Run on the lowest and the newest supported firmware.

## Open questions

Answers these prototypes wait on. None is a prototype.

- The lowest cluster firmware to support. `qblox-scheduler` 1.x names 0.17.0 and nothing from 2.0.0 up, while
  `qblox-instruments` from 1.1.0 names 0.13.0 up to 3.0.0 and the newest firmware is 2.2.1. Ask Qblox which is
  right. Needed by prototype 9; until then the transport accepts what `qblox-instruments` 1.4 accepts.
- The licence of `qblox-applications`, which is not on PyPI. Needed by prototype 4.
- Whether SPI rack settings need a configuration file; `qblox-scheduler` has none to follow. Needed by
  prototype 7.
- The GitHub remote. The documentation workflow has never run, and its mdBook 0.5.4 is newer than the 0.4.52
  the site was built with locally.

## Later

- Real-time control flow: branching on a measurement within a shot.
- Presto: ask IMP for the licence and the wire protocol before anything else.
- Other controllers.
