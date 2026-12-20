# Roadmap

What is left to do. Development is a series of prototypes, each more capable than the last. A prototype is
working software: it runs end to end, has automated tests, is shown working, and is tagged, so its documentation
stays available.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. The design the
prototypes grow into is in [DESIGN.md](./DESIGN.md).

Prototype 20 waits for a real cluster and SPI rack. Prototypes 24 to 27, [the twin](./DESIGN.md#the-twin),
wait for nothing, and are done in order. `rfqontrol-tuner`, a repository of its own, needs prototype 24 for
its tests.

## Prototype 20: real hardware

All of the above runs on a real cluster and SPI rack. This is the first release meant for use.

- Run on the lowest and the newest supported firmware: 0.13.0, and the newest below 3.0.0. A cluster is
  taken or refused by the SCPI version it reports, as `qblox-instruments` does; refuse one by its firmware
  version too, once a real cluster shows which field of its identity carries it.
- Run the tests on Windows: the emulated SPI rack is on a socket there, and was run on one on macOS only.
- Run on a real SPI rack: what a controller answers while it is locked, what a module powers up as, and that a
  span changes without a jump, are checked against an emulator only.
- External local oscillators: a schedule through an IQ mixer, with the oscillator set from `generic`.
- Automatic mixer calibration: how long a module takes to calibrate, against the timeout of the connection,
  and that the corrections it finds are kept when the sequencer is configured again.
- Conditional playback: that 364 ns after an acquisition is when its result is counted, that a phase shift
  in a conditional is skipped with it, and that a result sent before a count is set back is never counted
  after it. The emulator plays each of these so, and also takes that a `wait` under a condition that does
  not hold is skipped as a `play` is, that the condition is asked at each instruction, and that a trigger
  counted on an input is sent 364 ns after it rises.
- Run on a real QTM: that it names itself `cluster_qtm`, that a channel takes the settings `prepare` writes,
  what its scope gives for a trace and for a trace of times, and that a window with no trigger leaves a bin
  as the results read it. All are checked against the emulator and the source of `qblox-instruments` only.
- Calibrate a `CZ` on a real pair of qubits: the flux pulse here is one square pulse, with no compensation for
  the distortion of the flux line.
- The assembler of a real cluster: that its log reads as the one `qblox-instruments` ships, which the
  emulator follows, and that a QRM refuses a program longer than 12,288 instructions.
- What the emulated cluster plays, which follows the documentation of Qblox and tergite-twin: the flag a
  wait shorter than 4 ns raises, whether a result equal to the threshold counts, how far the scope records,
  and that demodulation is late by the delay set, as the emulator, with no latency of its own, takes it.

## Prototype 24: a transmon and its resonator

`rfqontrol-twin`: resonator spectroscopy, qubit spectroscopy, a Rabi oscillation, a Ramsey fringe and a T1
decay, each written as an OpenQASM 3 program and run through rfqontrol, measure back the chip's parameters.

- The chip's and the wiring's files, and the check of one against the other and against the emulated
  instruments.
- A feedline: its resonators' transmission, each dip moved by its transmon's level and pulled to its bare
  frequency by a strong tone; cable gains, noise from a seed, and time of flight.
- A transmon of three levels: drives, relaxation and dephasing through a whole run, and a reading that draws
  its level.
- `phase_direction`, with a virtual Z shown turning the right way under each.
- Choose the linear algebra crate here, by the matrix exponential and the speed of a 9 by 9 superoperator.
- The `rfqontrol-twin` binary, beside `rfqontrol-emulator`'s.
- Compare each of the five measurements with tergite-twin on the same chip.

## Prototype 25: couplers

A coupler spectroscopy and a CZ chevron are measured on two transmons and their coupler.

- A coupler's frequency from the current of the emulated SPI rack, S4g and D5a, and from its flux line.
- A parked coupler: the shift of its transmons and their resonators, the avoided crossing, and the static ZZ.
- A cell of two transmons and the coupler whose line plays; flux pulses, with the carrier followed.
- Two tones that overlap on one line, and a flux pulse while a transmon of its cell is driven: tergite-twin
  refuses both.
- Compare the chevron with tergite-twin's.

## Prototype 26: fold the shots

A recalibration of a coupled pair, which takes tergite-twin six minutes, is run in seconds.

- Fold the repetitions that repeat, with the results unchanged by it: the same seed measures the same, folded
  or not.
- Measure where a run's time goes before changing anything, and keep the measurement as a benchmark.

## Prototype 27: the twin from other languages

A Python test and a Go test start a twin, run a program on it and stop it.

- `rfqontrol-twin-ffi`: start from the chip's and the wiring's text and a seed, read each address, stop.
- The Python and Go wrappers of it, and their tests moved from set bins to the twin where that tests more.
- `start_all_sequencers`, `stop_all_sequencers`, `delete_acquisition_data` and `store_scope_acquisition`
  in the C ABI, Python and Go, which have them only in Rust so far.

## Open questions

Answers these prototypes wait on. None is a prototype.

- Whether `qblox-applications`, which is not published, reads the transmon element as rfqontrol does. Its
  fields here are those of `qblox-scheduler`'s shipped example, and its gates those of `quantify-scheduler`'s
  transmon. Needed by prototype 20.
- Whether SPI rack settings need a configuration file; `qblox-scheduler` has none to follow. For now a program
  sets its rack itself, as `examples/run_two_qubits` does. Needed by prototype 20.
- Whether the driver of `qblox-instruments` can connect to the emulated cluster over TCP. If it can, the
  Python stack runs on the twin too, and each is a check of the other. Asked in prototype 22.
- Whether the twin's files stay exactly tergite-twin's, so one chip file serves both. Needed by prototype 24.
- How `rfqontrol-tuner` depends on rfqontrol before either is published. A git dependency on one commit is
  assumed, and on a tag once prototypes are tagged: none is yet.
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
  cluster counts a result and when it forgets one. The emulator plays what the documentation says of
  that; they wait for the conditional playback of prototype 20 to confirm it.
- The QTM in the emulator: its digital outputs, and time tags, counts and scope data of what reaches its
  inputs. It needs times finer than a nanosecond, and an input that turns volts into triggers, which the
  documentation of Qblox does not say enough about to emulate, and nothing in the twin sends to a
  QTM. Until then an emulated QTM keeps its settings and plays nothing.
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
- A loop that the instrument runs over the points of a sweep, with the amplitude, frequency, phase or wait of
  each pass in a register. A `for` of a program is written out, one acquisition after another, so a long sweep
  is compiled in parts: `rfqontrol-tuner` does so.
- Play the mixer corrections of a sequencer, `corr_gain_ratio` and `corr_phase_offset_degree`, and the
  offsets of a module's outputs: the emulator keeps them and plays none, since how a cluster applies them is
  not published.
- Run the driver of `qblox-instruments` against the emulator: from 1.0 it opens a connection of its own to
  each module, on a port that the cluster's address resolves to, and the emulator listens on one port.
- Come closer to a real chip in the twin, each off unless the chip's file asks for it: crosstalk between
  lines, a residual excited population, mixers with leakage and an image, and parameters that drift.
- Play clusters together in the twin only when they share a reference clock or a trigger.
- Presto: ask IMP for the licence and the wire protocol before anything else.
- Other controllers.
