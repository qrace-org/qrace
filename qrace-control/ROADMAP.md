# Roadmap

What is left to do. Development is a series of prototypes, each more capable than the last. A prototype is
working software: it runs end to end, has automated tests, is shown working, and is tagged, so its documentation
stays available.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. The design the
prototypes grow into is in [DESIGN.md](./DESIGN.md).

## Prototype 8: pulses in the program

An OpenQASM 3 program that has `cal` and `defcal` blocks and gate definitions is run.

- Parse the bodies of `cal` and `defcal`, which the parser now keeps as text: the calls and assignments
  inside them.
- Convert `cal` and `defcal` bodies to pulse-level operations.
- Use gate definitions when converting gates.
- The gate modifiers `inv`, `pow`, `ctrl` and `negctrl`.

## Prototype 9: real hardware

All of the above runs on a real cluster and SPI rack. This is the first release meant for use.

- The rest of the gate library.
- The rest of OpenQASM 3: control flow, variables, assignments, `let`, subroutines, `input`, bits joined into
  registers, `stretch`, `dt`, durations of gates and boxes, and `include` of a program's own files.
- The line and column of an error as fields of their own, in Rust, the C ABI and the wrappers.
- The rest of the device compiler: scheduling as late as possible, repeated inner schedules, loops, conditional
  playback, several placements of one operation, and the acquisition protocols that count triggers and tag
  times.
- The rest of the Qblox compiler: pulses that overlap on one port and clock, ramps longer than 2 µs, real
  inputs, digital channels, real mode on real outputs, external local oscillators, and automatic mixer
  calibration.
- Set module and sequencer parameters from Python, Go and C; only Rust has the calls.
- Run on the lowest and the newest supported firmware.
- Run on a real SPI rack: what a controller answers while it is locked, what a module powers up as, and that a
  span changes without a jump, are checked against an emulator only.
- An SPI rack emulator on Windows, where there is no pseudo-terminal.
- Calibrate a `CZ` on a real pair of qubits: the flux pulse here is one square pulse, with no compensation for
  the distortion of the flux line.
- The other gates on several qubits of `stdgates.inc`: `swap`, `cy`, `cp`, `crz`, `ch`, `ccx` and the like, from
  `CZ` and the gates on one qubit.
- A ramp on an SPI rack that can be stopped, from another thread and by Ctrl-C in Python, and `is_ramping`.

## Open questions

Answers these prototypes wait on. None is a prototype.

- The lowest cluster firmware to support. `qblox-scheduler` 1.x names 0.17.0 and nothing from 2.0.0 up, while
  `qblox-instruments` from 1.1.0 names 0.13.0 up to 3.0.0 and the newest firmware is 2.2.1. Ask Qblox which is
  right. Needed by prototype 9; until then the transport accepts what `qblox-instruments` 1.4 accepts.
- Whether `qblox-applications`, which is not published, reads the transmon element as rfqontrol does. Its
  fields here are those of `qblox-scheduler`'s shipped example, and its gates those of `quantify-scheduler`'s
  transmon. Needed by prototype 9.
- Whether SPI rack settings need a configuration file; `qblox-scheduler` has none to follow. For now a program
  sets its rack itself, as `examples/run_two_qubits` does. Needed by prototype 9.
- The Go module path. It is `github.com/chalmersnextlabs/rfqontrol/bindings/go`, a guess until the GitHub remote
  exists.
- How the wrappers are packaged: wheels for Python, and a prebuilt library for Go, which today links the one in
  `target/release`.
- The GitHub remote. The documentation workflow has never run, and its mdBook 0.5.4 is newer than the 0.4.52
  the site was built with locally.

## Later

- Real-time control flow: branching on a measurement within a shot.
- Presto: ask IMP for the licence and the wire protocol before anything else.
- Other controllers.
