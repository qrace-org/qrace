# Roadmap

What is left to do. Development is a series of prototypes, each more capable than the last. A prototype is
working software: it runs end to end, has automated tests, is shown working, and is tagged, so its documentation
stays available.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. The design the
prototypes grow into is in [DESIGN.md](./DESIGN.md).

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
- Run on a real QTM: that it names itself `cluster_qtm`, that a channel takes the settings `prepare` writes,
  what its scope gives for a trace and for a trace of times, and that a window with no trigger leaves a bin
  as the results read it. All are checked against the emulator and the source of `qblox-instruments` only.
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
- A `ConditionalOperation` on a result acquired outside the loop that the instrument runs it is in, a
  result to play on that is acquired in a conditional, and a loop in a conditional. Each turns on when a
  cluster counts a result and when it forgets one, which the emulator, playing no program, cannot show:
  they wait for the conditional playback of prototype 20.
- An `if` on a bit that was measured into in an `if` on what is measured: a cluster plays on the last result
  that was sent, which is an older one when the outer `if` did not hold. An `if` in a box on a bit that was
  measured outside it, and an `if` in another whose conditions are not one operator on bits: a cluster takes
  one of six operators on a set of results.
- `stretch`, `durationof` and `get_phase`: how long a gate takes and what phase a frame has are known when
  the schedule is compiled for a device, which is after the program is converted. They need durations and
  phases that are worked out there, which a schedule has no place for yet.
- The fewest gates for a matrix on two qubits, which is three `CNOT`: a power that is not a whole number of a
  gate on several qubits is built from gates with controls, which is correct and long.
- An `output` that is not of bits: the results hold what a cluster measures, and have no place yet for a
  value that a program works out.
- Presto: ask IMP for the licence and the wire protocol before anything else.
- Other controllers.
