# Roadmap

What is left to do. Development is a series of prototypes, each more capable than the last. A prototype is
working software: it runs end to end, has automated tests, is shown working, and is tagged, so its documentation
stays available.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. The design the
prototypes grow into is in [DESIGN.md](./DESIGN.md).

## Prototype 18: the rest of the language

- An `if` on a bit that is 0, on several bits, with an `else`, in another, and on a bit that a `defcal` or a
  box with a duration measured into. A measurement in an `if`. A `while` and a `switch` on what is measured.
- A bit as the argument of a subroutine, and a `bit` it returns that is not a measurement.
- A call of a subroutine in a gate definition and in the size of a register.
- A part of an array as a value, and a set of indexes of an array.
- An `output` that is not of bits, and an array as an `input`.
- `stretch` and `durationof`, which need how long a gate takes when the program is converted.
- A gate with a duration in a gate definition.
- `get_phase`, which needs the phase of a frame when the program is converted.
- A bit and an array that are declared in a calibration.
- `let` of a frame, a port or a waveform.
- The fewest gates for a matrix on two qubits, which is three `CNOT`: a power that is not a whole number of a
  gate on several qubits is built from gates with controls, which is correct and long.

## Prototype 19: the QTM

A module of its own kind: it has no waveforms, and its eight channels are each an input or an output.

- Digital inputs and outputs of a QTM, `Timetag` and `TimetagTrace`, and counting triggers on a digital input.
- A `fine_start_delay` or `fine_end_delay` of a count of triggers or of a `MarkerPulse`.
- A `ConditionalOperation` on a result acquired outside the loop that the instrument runs it is in, a
  result to play on that is acquired in a conditional, and a loop in a conditional.
- A QTM in the cluster emulator.

## Prototype 20: real hardware

All of the above runs on a real cluster and SPI rack. This is the first release meant for use.

- Run on the lowest and the newest supported firmware.
- Run the tests on Windows: the emulated SPI rack is on a socket there, and was run on one on macOS only.
- Run on a real SPI rack: what a controller answers while it is locked, what a module powers up as, and that a
  span changes without a jump, are checked against an emulator only.
- External local oscillators: a schedule through an IQ mixer, with the oscillator set from `generic`.
- Automatic mixer calibration: how long a module takes to calibrate, against the timeout of the connection,
  and that the corrections it finds are kept when the sequencer is configured again.
- Conditional playback: that 364 ns after an acquisition is when its result is counted, that a phase shift
  in a conditional is skipped with it, and that a result sent before a count is set back is never counted
  after it.
- Calibrate a `CZ` on a real pair of qubits: the flux pulse here is one square pulse, with no compensation for
  the distortion of the flux line.

## Open questions

Answers these prototypes wait on. None is a prototype.

- The lowest cluster firmware to support. `qblox-scheduler` 1.x names 0.17.0 and nothing from 2.0.0 up, while
  `qblox-instruments` from 1.1.0 names 0.13.0 up to 3.0.0 and the newest firmware is 2.2.1. Ask Qblox which is
  right. Needed by prototype 20; until then the transport accepts what `qblox-instruments` 1.4 accepts.
- Whether `qblox-applications`, which is not published, reads the transmon element as rfqontrol does. Its
  fields here are those of `qblox-scheduler`'s shipped example, and its gates those of `quantify-scheduler`'s
  transmon. Needed by prototype 20.
- Whether SPI rack settings need a configuration file; `qblox-scheduler` has none to follow. For now a program
  sets its rack itself, as `examples/run_two_qubits` does. Needed by prototype 20.
- The Go module path. It is `github.com/chalmersnextlabs/rfqontrol/bindings/go`, a guess until the GitHub remote
  exists.
- How the wrappers are packaged: wheels for Python, and a prebuilt library for Go, which today links the one in
  `target/release`.
- The GitHub remote. The documentation workflow has never run, and its mdBook 0.5.4 is newer than the 0.4.52
  the site was built with locally.

## Later

- What the [Qblox compiler](docs/src/reference/qblox-compiler.md#not-supported-yet) lists as not supported
  yet and no prototype names: the QRC and the QSM, `rf_output_on: auto`, `mix_lo: false`,
  `downconverter_freq`, `crosstalk`, `distortion_corrections`, optical modulators, and other
  interpolations of a `NumericalPulse`.
- Presto: ask IMP for the licence and the wire protocol before anything else.
- Other controllers.
