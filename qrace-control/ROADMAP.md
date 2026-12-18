# Roadmap

What is left to do. Development is a series of prototypes, each more capable than the last. Every prototype runs
end to end, is shown working, and is tagged, so its documentation stays available.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. The design the
prototypes grow into is in [DESIGN.md](./DESIGN.md).

## Before the first prototype

- Write the licence header block every source file copies, and add it to `docs/publish.sh`.
- Settle the lowest cluster firmware to support. `qblox-scheduler` 1.x names 0.17.0 and nothing from 2.0.0 up,
  while `qblox-instruments` from 1.1.0 names 0.13.0 up to 3.0.0 and the newest firmware is 2.2.1. Ask Qblox which
  is right, and what the driver does on a firmware outside the range.
- Check the licence of `qblox-applications`.
- Set up the Cargo workspace and CI running `cargo fmt`, `cargo clippy` and `cargo test`.
- Publish the documentation site once from GitHub. The workflow has never run, and its mdBook 0.5.4 is newer
  than the 0.4.52 the site was built with locally.

## Prototype 1: run a hand-written sequence

From Python and from Go, connect to an emulated cluster, upload a hand-written Q1ASM sequence, run it, and read
back what it acquired.

- Write down the SCPI commands and binary block layouts `qblox-instruments` uses to connect, check the firmware,
  upload a sequence, arm, start, stop, and fetch acquisitions.
- A cluster emulator that speaks SCPI over a socket. Check first whether tergite-twin's simulated cluster can be
  put behind one.
- The transport: connect, identify, refuse firmware below the lowest supported, read the error queue.
- Upload a sequence; arm, start, stop, and read the sequencer status; fetch acquisitions.
- The C ABI for the above, with its generated header.
- The Python wrapper and the Go wrapper.

## Prototype 2: compile pulses for one qubit

Compile a timed schedule of pulses and one acquisition on a single qubit into Qblox instructions, and run it.

- Write down how `qblox-scheduler` turns a timed schedule into Q1ASM, waveforms, weights, acquisitions and
  settings, and how it reads the hardware configuration.
- The timed schedule, with the pulses and acquisition a single-qubit experiment needs.
- Read the hardware configuration, as JSON and as YAML.
- Compile for one control module and one readout module.
- Set module and sequencer parameters over the transport.
- Compare the compiled instructions with `qblox-scheduler`'s for the same schedules.

## Prototype 3: gates on one qubit

Run a schedule of `Rxy`, `Rz`, `Measure` and `Reset` on one qubit, given a device configuration.

- Write down each compilation pass from a schedule to a timed schedule, and how the transmon element in
  `qblox-applications` turns each gate into pulses.
- The schedule, with gate-level and pulse-level operations.
- Read the device configuration, as JSON and as YAML.
- Compile a schedule into a timed schedule, pass by pass.
- Return results per acquisition label, as IQ values or thresholded bits.
- Compare the timed schedules with `qblox-scheduler`'s.

## Prototype 4: OpenQASM 3 for one qubit

Run a gate-level OpenQASM 3 program on one qubit and return its bits.

- Write down the grammar rules and syntax tree nodes to port from `openqasm3`, and how each standard gate maps to
  the gate library.
- A lexer and hand-written parser for declarations, gates, `measure`, `reset`, `delay` and `barrier`.
- Syntax errors that say where they are.
- Convert a syntax tree to a schedule, decomposing gates outside the gate library.
- Compare the syntax trees with the Python reference's on its own test programs.

## Prototype 5: two qubits

Run a two-qubit OpenQASM 3 program with `CZ`, with the flux bias set on an SPI rack.

- Write down the byte layouts `spirack` uses for the controller module and the S4g and D5a modules.
- An SPI rack emulator that speaks over a serial port.
- The SPI rack transport: set and read currents on S4g and voltages on D5a modules, from Rust, Python and Go.
- Decide whether SPI rack settings need a configuration file; `qblox-scheduler` has none to follow.
- Edges in the device configuration, `CZ` and `CNOT`, and the flux port.
- Several modules in one cluster, started together.

## Prototype 6: pulses in the program

Run an OpenQASM 3 program that has `cal` and `defcal` blocks and gate definitions.

- Write down the grammar rules and syntax tree nodes to port from `openpulse`, and how an OpenPulse port and frame
  map to a port and clock.
- Parse `defcalgrammar`, `cal`, `defcal`, `extern`, and the calls and assignments inside them.
- Convert `cal` and `defcal` bodies to pulse-level operations.
- Use gate definitions when converting gates.

## Prototype 7: real hardware

Run all of the above on a real cluster and SPI rack. This is the first release meant for use.

- The rest of the gate library.
- Run on the lowest and the newest supported firmware.
- Release.

## Later

- Real-time control flow: branching on a measurement within a shot.
- Presto: ask IMP for the licence and the wire protocol before anything else.
- Other controllers.
