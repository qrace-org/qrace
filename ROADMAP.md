# Roadmap

What is left to do in all of qrace. The commit that finishes an item deletes it here, and one that finds or leaves a gap adds
it. How the parts work today is in the design of each: [SDK](./qrace-sdk/docs/src/design.md),
[control](./qrace-control/docs/src/design.md), [tuner](./qrace-tuner/docs/src/design.md),
[backend](./qrace-backend/docs/design.md).

## Where it stands

| Component | Works, in all ten languages | Has not been done |
| --- | --- | --- |
| `qrace-sdk` | Building, drawing, simulating, fitting and sending circuits | A few rare parts of OpenQASM 3 |
| `qrace-control` | Compiling and running on an emulated cluster, and setting an emulated SPI rack | Any run on a real instrument |
| `qrace-twin` | A chip of transmons and couplers, with noise | Mixers' errors, and the QTM module |
| `qrace-tuner` | From rough values to a CZ, on simulated chips | Any real chip |
| `qrace-backend` (a program) | Jobs, bookings and recalibration, on simulated devices | Any real device |

| Packages | Made and tested | Not yet |
| --- | --- | --- |
| Every language | Linux on x86_64 | On its language's registry, but for Python |
| Python, JavaScript, Java, C#, C++, Go | macOS on Apple silicon, by hand | Tested there by CI |
| Swift, Ruby, Dart | Scripts that build them on macOS | Tested there |
| R | Linux | macOS |

## 1. After the first release

- The packages of each language on its registry, after the first release. Python's are on PyPI, and
  [the others' wait for their accounts](./CONTRIBUTING.md#registries-of-the-other-languages).
- A certificate of Apple's, without which macOS refuses the backend's installer until its user allows it.

## 2. Real hardware

Everything so far has run against emulators. This is what a real cluster, SPI rack and chip have to confirm.

### The control library

- Run on the lowest and the newest supported firmware: 0.13.0, and the newest below 3.0.0. A cluster is taken or refused by
  the SCPI version it reports; refuse one by its firmware version too, once a real cluster shows which field carries it.
- The SPI rack: what a controller answers while it is locked, what a module powers up as, and that a span changes without a
  jump.
- External local oscillators: a schedule through an IQ mixer, with the oscillator set from `generic`.
- Automatic mixer calibration: how long a module takes, against the timeout of the connection, and that the corrections it
  finds are kept when the sequencer is configured again.
- Conditional playback: that a result counts 364 ns after its acquisition, that a phase shift in a conditional is skipped
  with it, that a result sent before a count is set back is never counted after it, that a `wait` is skipped as a `play` is,
  that the condition is asked at each instruction, and that a trigger counted on an input is sent 364 ns after it rises.
- The QTM: that it names itself `cluster_qtm`, that a channel takes the settings `prepare` writes, what its scope gives for a
  trace and for a trace of times, and that a window with no trigger leaves a bin as the results read it.
- A `CZ` on a real pair of qubits: the flux pulse is one square pulse, with no compensation for the flux line's distortion.
- The assembler: that its log reads as the one `qblox-instruments` ships, and that a QRM refuses a program longer than
  12,288 instructions.
- What the emulated cluster assumes: the flag that a wait shorter than 4 ns raises, whether a result equal to the threshold
  counts, how far the scope records, and that demodulation is late by the delay set.
- Whether `qblox-applications`, which is not published, reads the transmon element as qrace-control does.
- Whether SPI rack settings need a configuration file. For now a program sets its rack itself.

### The tuner

- Tune a chip from rough values to a CZ, and compare each node's values with tergite-tuner's on the same chip, the same day.
- Time a full tune-up against tergite-tuner's. If programs written out are too slow, have the control library loop over a
  sweep on the instrument.
- Whether three states are read out where tergite-tuner's weighing puts them. On a chip whose dispersive shift is wider than
  its resonator it can pick the dip in 2, where 0 and 1 read alike: of `three_transmons`, q1 is told apart 82% of the time,
  the others 98%.
- How each node's pulses compare with tergite-tuner's as timed schedules. Only its `drag` has been compared.

### The backend

- Run a device's jobs and recalibrations, and compare the counts and calibrations with those it gave before.
- A delay or a barrier on a frame that is not calibrated leaves no operation, and the control library takes its name for a
  qubit's, so the backend converts such a circuit twice to have the pulse limits refuse it.

## 3. The languages and their packages

- Test every language's packages on macOS and on Linux on arm64 in CI. Swift needs Swift 6 on the Mac.
- `inspect_program` in C++, Java and R, and stopping a ramp in R, as Python has them.
- Every language downloads the result of a finished job twice.
- Go: calls take no `context` but for the two that wait for a job; the module needs the library in it to be fetched by its
  address; and the tuner's module should take the control library's own types once that is so.
- Swift: a package named by its address and a version, with the libraries inside it. Swift takes one that says where its
  libraries are from a folder only.
- R: a package on macOS, and a maintainer's address, which R demands; it has one of `example.org`.
- Dart: a build hook, so that `dart build` puts the libraries beside a program, and a trial in a Flutter app.
- Linux with musl, as Alpine has.
- An enum in the C interface wherever a `uint32_t` takes an enum's value or 0 for a default, as the strategy of
  `qrace_control_operation_loop` does.

## 4. The SDK

- An alias (`let`) that joins bits a block declares with bits declared outside every block.
- Durations in `dt`, `stretch`, `durationof`, and a gate or a `box` with a duration, which depend on the device.
- Integers of more than 64 bits.
- A result that takes a server more than 30 seconds to begin to send is given up on, however large it is.

## 5. The cloud

- `qrace-ui`, its web pages, as a project of their own on its public API. Until then people sign in and make their tokens with
  a program or `curl`.
- Try it with a real provider of logins, a real mail server and a laboratory's network. All three were stand-ins so far.
- A cloud is one process. Several would share the links of the backends, over the database or a queue.
- A backend whose laboratory chooses what its cloud may do: administer the device or not, send pulses or not.
- Callbacks in every language, for what happens in a cloud of one's own, as `CloudServer` starts.
- Its crates on crates.io.

## Later

### The system

- Windows, then phones. Nothing is built for either.
- `qrace tuner`, a command that calibrates a chip from a terminal.

### The SDK

- A build for the browser, and a page to try circuits on.
- A language server for OpenQASM 3, for editors, and drawings in notebooks.
- An SVG drawing with a colour for each kind of gate, folded to the width of a page.
- Several runs side by side in one histogram, and probabilities in place of counts.
- Julia, MATLAB, PHP, Perl, Fortran and OCaml, each when someone needs it.
- Simulators on a GPU and by tensor networks, error mitigation, QIR, and the servers of others than tergite.

### The control library and the twin

- What the [Qblox compiler](./qrace-control/docs/src/reference/qblox-compiler.md#not-supported-yet) lists as not supported
  yet: the QRC, the QSM and optical modulators.
- A `ConditionalOperation` on a result acquired outside the loop it is in, a result to play on that is acquired in a
  conditional, and a loop in a conditional. Each turns on when a cluster counts a result and when it forgets one, so they
  wait for real hardware.
- A condition that is none of the six operators a cluster takes on a set of results, such as `a && !b`.
- The QTM in the emulator, which needs times finer than a nanosecond and an input that turns volts into triggers.
- The mixer corrections of a sequencer and the offsets of a module's outputs, which the emulator keeps and does not play.
- Repetitions the twin works out once. Each shot costs bookkeeping in proportion to its samples: one chip's chain to
  `ramsey_correction` takes 185 s at 1024 shots and 37 s at 200.
- Other controllers with a published protocol and no private package. QICK fits, through a server on the board. Presto would
  if IMP published its protocol. Tabor Proteus does not: it has no phase or frequency set per pulse.

### The tuner

- A search over `cz_parametrization`'s currents, so that a broad sweep costs little more than one current.
- `coupler_dc_spectroscopy` stores no curve for about one coupler in nine swept over ±3 mA with its qubits' pull, and one in
  six if their peaks are off by up to two steps. A sweep that follows the qubit would pull more and keep to the crossings.
- `coupler_dc_spectroscopy` stores a wrong curve for a few couplers whose qubits' peaks are off by up to two steps: about
  one in 3000 swept over ±3 mA, and one in 200 over ±1.5 mA. Where its junctions are unequal by 0.3, about one in 60.
- A node that measures how far the currents of couplers reach each other's SQUIDs.
- What `tof`, the time of flight, measures: tergite-tuner names the node and does not implement it.
- The faster searches in tergite-tuner itself, whose nodes these follow.
- A plot of each node, outside the library.
- Other elements than a fixed-frequency transmon with a tunable coupler.
