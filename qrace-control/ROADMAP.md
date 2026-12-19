# Roadmap

What is left to do. Development is a series of prototypes, each more capable than the last. A prototype is
working software: it runs end to end, has automated tests, is shown working, and is tagged, so its documentation
stays available.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. The design the
prototypes grow into is in [DESIGN.md](./DESIGN.md).

## Prototype 10: inputs and subroutines

A program takes values from who runs it, and has parts of its own to call.

- `input` values, given when a program is compiled, from Rust, Python, Go and C.
- A call of a subroutine inside a larger expression, a bit or an array as its argument, and a `bit` it returns
  that is not a measurement.
- `include` of a program's own files.
- Arrays, a `for` over an array or a register, and `sizeof`.
- A bit that is given a value, bits declared in a block, an assignment to a part of a variable, and `~`.

## Prototype 11: durations

- The duration of a `box` and of a gate, and `durationof`.
- `stretch`, and the unit `dt`.

## Prototype 12: the rest of OpenPulse

- The waveforms `sine`, `sech`, `gaussian_square`, `mix` and `sum`.
- Gates, control flow, variables that change and subroutines in a calibration.
- Arguments of a `defcal` that are not angles.
- A `defcal` for a gate with a modifier or in the body of a `gate`.
- The phase of a frame after a gate the device configuration does.
- `set_scale` and `shift_scale`, and `get_phase`, `get_frequency` and `get_scale`.

## Prototype 13: fewer gates

- The rest of the gate library.
- Fewer gates for what gate modifiers make: a gate with several controls is now built from controlled roots,
  which is correct and long, and nothing merges rotations that follow one another.
- `pow` with an exponent that is not a whole number, of gates on several qubits.

## Prototype 14: the rest of the device compiler

- Scheduling as late as possible, repeated inner schedules, loops, and several placements of one operation.
- Conditional playback, and with it an `if` on what is measured.
- The acquisition protocols that count triggers and tag times.
- The bits of a register joined into one number in the results.

## Prototype 15: the rest of the Qblox compiler

- Pulses that overlap on one port and clock, and ramps longer than 2 µs.
- Real inputs, digital channels, and real mode on real outputs.
- External local oscillators, and automatic mixer calibration.

## Prototype 16: the rest of the SPI rack

- A ramp that can be stopped, from another thread and by Ctrl-C in Python, and `is_ramping`.
- An SPI rack emulator on Windows, where there is no pseudo-terminal.

## Prototype 17: real hardware

All of the above runs on a real cluster and SPI rack. This is the first release meant for use.

- Run on the lowest and the newest supported firmware.
- Run on a real SPI rack: what a controller answers while it is locked, what a module powers up as, and that a
  span changes without a jump, are checked against an emulator only.
- Calibrate a `CZ` on a real pair of qubits: the flux pulse here is one square pulse, with no compensation for
  the distortion of the flux line.

## Open questions

Answers these prototypes wait on. None is a prototype.

- The lowest cluster firmware to support. `qblox-scheduler` 1.x names 0.17.0 and nothing from 2.0.0 up, while
  `qblox-instruments` from 1.1.0 names 0.13.0 up to 3.0.0 and the newest firmware is 2.2.1. Ask Qblox which is
  right. Needed by prototype 17; until then the transport accepts what `qblox-instruments` 1.4 accepts.
- Whether `qblox-applications`, which is not published, reads the transmon element as rfqontrol does. Its
  fields here are those of `qblox-scheduler`'s shipped example, and its gates those of `quantify-scheduler`'s
  transmon. Needed by prototype 17.
- Whether SPI rack settings need a configuration file; `qblox-scheduler` has none to follow. For now a program
  sets its rack itself, as `examples/run_two_qubits` does. Needed by prototype 17.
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
