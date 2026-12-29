# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions are
`{year}.{month}.{patch}`.

## [Unreleased]

### Added

- `qrace_control_schedule_with_repetitions` makes a copy of a schedule that is run another number of times. Over the C ABI, a
  schedule converted from a program ran once.
- Go: `qblox.ReadSequence` and `ParseSequence` read a sequence file. The example's own reader kept the last of two equal
  names, dropped a misspelled key and ignored case.
- `qrace_control_sequence_read` and `Sequence::from_json` read a sequence file, and refuse an attribute it lacks and a name given
  twice. The C ABI had no reader of one.
- C#, C++, Dart, Java, JavaScript, R, Ruby and Swift: schedules built in code, sequencers one by one, SPI racks, the
  outputs of a program and the joined bits of a register, a chip and a wiring made of values, and twins of several
  clusters, as the Python wrapper has them.
- C++, C#, Dart, Java, R, Ruby and Swift: converting a program to a schedule, its loop strategy, repetitions for a
  schedule, and, but in C++, Java and R, inspecting a program, as Python has. Go has the repetitions too.
- Java: `CompileOptions` has a `loopStrategy`, and `TwinOptions` an `idn` and `otherClusters`. Each keeps the
  constructor it had.
- JavaScript: `convertToSchedule` and `inspectProgram`, which the Python and Go wrappers have.
- JavaScript: `repetitions` for `convertToSchedule`, and `Schedule.withRepetitions(n)`, as Python has. A converted
  program ran once.
- JavaScript: the option `loopStrategy` of `compile`, `convertToSchedule` and `computeOutputs`, as Python and Go have
  it. A loop that the instrument can step could not be written out.
- JavaScript: the package runs on Bun and on Deno as on Node, and `npm run test:bun` and `test:deno` run its tests
  there. Deno read the package as a module and found none of its names, since it did not say that it is CommonJS.
- C++: CMake finds the package, with `find_package(qrace-control)` and the targets `qrace::control` and
  `qrace_control::twin`. Only pkg-config found it.
- `memory` in the `bindings.toml` of a C ABI names, by handle, the function that says how many bytes one holds, and the
  JavaScript layer tells them to the collector. It saw a few bytes for a handle that holds gigabytes, and let them pile up.
- The generator writes an array of enums for C#, and a handle among several results for JavaScript, where it is
  wrapped in its class. It refused both.
- The generator checks the functions it read against those the C header of the crate declares, in `include/<name>.h`.
  A function that a macro writes was left out of every wrapper without a word.
- `required` in the `bindings.toml` of a C ABI says which pointers to one value must be given, and a layer then takes
  the value itself. The map of `qrace_control_qblox_set_channel_map` and the values of a twin's chip or wiring could be left out
  in every layer, which the library refuses.
- The C ABIs give the version of the library that is loaded, with `qrace_control_get_version` and `qrace_twin_get_version`, and so
  does every generated layer. A program knew only the version its layer was generated from.
- `internal` in the `bindings.toml` of a C ABI keeps the generated layer of C# from the users of the package it is in.
  Its types were public, beside those of the package.
- `internal` takes `java` too, and the layer is then one class of the wrapper's package that is not public, with the
  others nested in it. A program on the class path, where no module hides a package, could call every class of the
  layer.
- `qrace-control`: `qasm::format` writes a program anew with its comments and a blank line where it has any. Writing a
  tree as text loses them.
- The generator writes the low layer of Go, for a library other than qrace-control: before, a wrapper for Go had to call
  and free by hand, as that of qrace-control does.
- The generator writes the low layer of Python, over `ctypes`, for a library whose wrapper is not written by hand as
  qrace-control's is: such a library had to declare each function and struct of its C ABI itself.
- `skip` in the `bindings.toml` of a C ABI says which functions wrappers leave out. Before, the generator wrote a wrapper
  that looked for functions the library has only when built with a feature, as qrace-tuner's twin.
- The generator writes the low layer of C++, as headers for C++17, in `bindings/cpp/generated`: C++ had only the C ABI,
  whose memory a program frees by hand.
- The generator writes the low layer of Swift, in `bindings/swift/generated`: Swift could only import the C header, whose
  memory a program frees by hand.
- A package for Swift 6 or later, in `bindings/swift`: it compiles a program, runs it on a cluster, reads the results
  and starts a twin. Before, Swift had only the generated layer, which is the C ABI as it is.
- The generator writes the low layer of R, in `bindings/r/generated`: R calls no C function that is not made for it, so
  it had no way to the C ABI.
- A package for R 4.3 or later, in `bindings/r`: it compiles a program, runs it on a cluster, reads the results and
  starts a twin. Before, R had only the generated layer, which is the C ABI as it is.
- `shared` in the `bindings.toml` of a C ABI says which handles several threads may read at once, so that no layer makes
  the calls on them wait, or refuses them. Before, the generator took each handle for one call at a time.
- The generator writes the low layer of Dart, in `bindings/dart/generated`: Dart had to be told each function and struct
  of the C ABI by hand.
- A package for Dart 3.8 or later, in `bindings/dart`: it compiles a program, runs it on a cluster, reads the results
  and starts a twin. Before, Dart had only the generated layer, which is the C ABI as it is.
- The generator writes the low layer of Ruby, in `bindings/ruby/generated`: Ruby had to be told each function and struct
  of the C ABI by hand.
- A package for Ruby 3.2 or later, in `bindings/ruby`: it compiles a program, runs it on a cluster, reads the results
  and starts a twin. Before, Ruby had only the generated layer, which is the C ABI as it is.
- A package for C++17 or later, in `bindings/cpp`: it compiles a program, runs it on a cluster, reads the results and
  starts a twin. Before, C++ had only the generated layer, which is the C ABI as it is.
- A package for JavaScript and TypeScript, in `bindings/javascript`: it compiles a program, runs it on a cluster,
  reads the results and starts a twin. Before, Node had only the generated layer, which is the C ABI as it is.
- A package for C#, in `bindings/csharp`: it compiles a program, runs it on a cluster, reads the results and starts a
  twin. Before, .NET had only the generated layer, which is the C ABI as it is.
- A package for Java 22 or later, in `bindings/java`: it compiles a program, runs it on a cluster, reads the results
  and starts a twin. Before, Java had only the generated layer, which is the C ABI as it is.
- A chip of two qubits on the twin with its calibrated gates, in `crates/twin/twin/examples/data`, that runs
  `bell.qasm`. Before, no configuration in the repository read a 1 for a qubit in 1.
- A generator of wrappers for other languages, `qrace-control-bindgen` in `crates/tools/bindgen`: its first stage
  reads the Rust source of a C ABI and writes its functions, handles, structs and enums, and who frees what,
  to an `abi.json` that `cargo test` keeps up to date. Before, a new language meant declaring some 180
  functions by hand.
- The generator's second stage writes the low layer of a wrapper from `abi.json`, first for C#: P/Invoke
  declarations under records, handles that close themselves and an exception with the kind, line and column
  of a failure, in `bindings/csharp/generated`. Before, C# had no way to call the library.
- The generator writes the low layer for Java 22 or later, in `bindings/java/generated`: the functions called
  through Java's foreign function and memory API, under records, handles that are `AutoCloseable` and an
  exception with the kind, line and column of a failure. Before, Java had no way to call the library.
- The generator writes the low layer for JavaScript and TypeScript, in `bindings/javascript/generated`: a
  Node-API addon in Rust that links the library, an `index.js` with a class for each handle and an error with
  the kind, line and column of a failure, and an `index.d.ts`. A function that may take long returns a promise
  and runs off the event loop; before, Node had no way to call the library.
- The generator refuses a pointer beside an integer named as a length, and a text beside one, until
  `bindings.toml` states the length or, under `values`, that there is none. Before, it passed one value.
- The generator refuses a struct or an enum whose layout is not plain C, two types of one name, and a function
  that C finds under another name. Before, it wrote a wrong layout or left the function out.
- The generator takes what frees a handle from its name, `_free`, `_close` or `_stop`, or from `free` in
  `bindings.toml`. Before, a function that reset a handle could be taken for it.
- The generator refuses a function that returns a value and writes a result, which every layer dropped, and
  one named `<prefix>version`, a name the layers use.
- The generated layers throw a failure as an error class of the wrapper over them, if `bindings.toml` names one
  under `errors`. Before, a wrapper had to catch the layer's own error around every call to throw its own.
- The generated layer for JavaScript gives an array of `double`s as a `Float64Array`. Before, it was a common
  array, which for the state of 27 qubits filled Node's heap.
- `qrace-control-bindgen generate` removes only files that say at their top that they are generated. Before, it
  deleted every file in the folder that it had not written.
- An image for each language a wrapper is written in, with its compiler and package tool, each at one version:
  `tools/toolchains/Dockerfile`, built and used with `tools/toolchains/image.sh`. Before, testing a wrapper
  meant installing its language by hand, and .NET, R and a JDK of 22 or later were on no developer's machine.
- The matrices of gates on one and two qubits, and the gates a matrix is taken apart into, are public, in Rust:
  `qrace_control::gates`, the new crate `qrace-control-gates`. They were private to the conversion of a program, so a
  tool that simulates or rewrites circuits had to write its own.
- A syntax tree is written back as OpenQASM 3 with `to_string`, in Rust: a `Program`, a `Statement` or an
  `Expression` of `qrace_control::qasm::ast`. A tree that `parse` gave is written as a program that parses to the
  same tree; before, there was no way from a tree to text.
- `AGENTS.md`, and the layout rules in `CONTRIBUTING.md`.
- Readable-code rules in `CONTRIBUTING.md`.
- A snapshot of what each circuit of tergite-backend's corpus compiles to, which `cargo test` checks, and a
  performance suite run by hand that fails if a measure is more than a tenth worse than its baseline:
  `cargo test --release -p qrace-control --test performance -- --ignored --nocapture`.
- A program nests at most 64 levels deep, its blocks, calls, gate definitions, calibrations and
  includes counted together, and a deeper one is refused with the detail `too_deep`. A program that
  is accepted is converted in less than 1 MiB of stack in a debug build and 256 KiB in a release
  build. Some that were converted before are refused, such as a subroutine that calls itself in an
  `if` in a `for` more than 21 times, or a gate definition 64 deep that is used in a block.
- Converting takes at most 10 000 000 steps, statements, passes of loops, gates of definitions and
  the qubits and values they are on counted together, and a program that needs more is refused
  with the detail `too_much_work`. Boxes whose stretches are solved are inside one another at most
  3 deep.
- `Schedule.assigned_bits` and `initialized_bits`: the bits a converted program gives a value
  other than by measuring into them, which its acquisitions do not show.
- The OpenQASM gate `i`, the identity, as `id`; a program may define its own.
- What a program is refused for, in parts, beside the message: `Error.detail` (a `Detail`) in
  Rust, `QraceControlError.detail` (one of `qrace.control.errors`) and `.reason` in Python,
  `qrace_control_last_error_detail` in C and `Error.Detail` in Go.
- Details of a frequency below 0 Hz (`negative_frequency`), an argument of a gate that is no
  number (`not_a_number`), what is played and is no waveform (`not_a_waveform`), an index on
  what is no register (`not_a_register`), a gate on registers of different sizes
  (`register_sizes_differ`) and a frame instruction assigned to a bit (`not_a_capture`).
  `unknown_value` says whose argument the name is and whether a duration is needed, and
  `undeclared_bit` whether a capture is assigned to it. A qubit used twice within a library or
  defined gate is `repeated_qubit`, and a discarded `capture_v0` is `discarded_capture`.
- `program_rules.scalar_index`: index 0 or -1 of a qubit or bit that is not in a register is
  that qubit or bit.
- A capture assigned to more bits than one has the detail `capture_target`, and
  `index_out_of_range` and `not_a_register` say whether they are of what a capture is assigned
  to.
- `inspect_program` in Rust and Python (`qasm.Inspect` in Go, `qrace_control_qasm_inspect` in C): the registers, highest hardware qubit, `defcal`s and
  `extern`s of a program, and the frames its calibrations name, from parsing it alone.
- `max_operations` among the conversion options (Python, Go `MaxOperations`, and
  `qrace_control_conversion_options_set_max_operations` in C): a program whose schedule would have more
  is refused as it is converted, so that a short program cannot ask for millions of passes.
- A program that has an `if` on a measured bit is refused at conversion, in those words, for a
  device whose `program_rules.acquisitions` is `numbered`.
- OpenQASM `extern` of a built-in function of a calibration, such as a waveform generator or
  `capture_v1`, which changes nothing.
- `Schedule.calibration_blocks`: each `cal` and use of a `defcal` of a program converted for a
  device with `program_rules`, with how long its frames are busy.
- `program_rules` of a device configuration, used when a conversion is given the device: which element
  each program qubit is, a delay at the start of each repetition, a grid for delays, gates decomposed
  into `Rxy`, `Rz` and `CZ`, measurements that start together in runs, numbered integrated
  acquisitions, OpenPulse's sampling of waveforms, and frames the device publishes to calibrations.
  `shot_end_delay` waits at the end of each repetition, `frame_grid` ends what is on a published
  frame on a grid, and `capture_holds_frame` keeps a frame busy while it is captured on.
- A transmon takes `rxy.samples`, a sampled rotation, and `rz.phase_direction` and `rz.duration`; an
  edge takes `cz.flux_pulse`, a sampled flux pulse with waits.
- `Schedule.acquisitions`, the bit each numbered acquisition is for, and in Python
  `TimedOperation.operation`, `TimedSchedule.leaf_operations` and `Schedule.acquisitions`.
- `Cluster::arm` (`arm`, `qrace_control_qblox_arm`, `Arm`) arms the sequencers of instructions without starting them,
  so that clusters joined by SYNQ are each armed before any is started.
- A twin of several clusters: a wiring puts lines on modules of more than one, and its `synq` names those
  joined by SYNQ cables: once each takes the external reference, their sequencers wait for the armed ones
  of one another, as those of one cluster do. The others play on their own. The emulator
  starts such clusters with `ClusterEmulator::start_together`.
- OpenQASM `durationof`, as long as compiling its block for the device makes it
  (`ConversionOptions::device`, which `compile_with` sets; `device` of `convert_to_schedule` and
  `compute_outputs` in Python, `qrace_control_conversion_options_set_device` in C, `qasm.Options.Device` in Go).
- OpenQASM `stretch` in delays: in a `box`, solved so that its lines fill it; outside one, solved when
  the schedule is compiled for a device, so that lines end together between barriers.
- OpenPulse `get_phase`. Of a clock that device gates or a second frame also change, it is read when the
  schedule is compiled, and `shift_phase` and `set_phase` take it.
- The schedule operations `StretchDelay`, `Synchronize`, `ReadClockPhase`, `ShiftClockPhaseByReadings`
  and `SetClockPhaseByReadings` (`Operation::Deferred`), which compiling for a device resolves. In
  Python, Go and C too.
- An `output` of a `bool`, an `int`, a `uint`, a `float`, an `angle`, bits or an array of these is
  worked out on the host, for each repetition, from the measured bits: `compute_outputs` in Rust and
  Python, `qrace_control_compute_outputs` in C and `qblox.ComputeOutputs` in Go. Variables and bits may be given
  values worked out of measured bits, and `popcount` is evaluated.
- Loops that the instrument runs over the points of a sweep: a `SteppedOperation` in a `LoopOperation` steps
  the amplitude of a pulse, a frequency, a phase shift or a delay from pass to pass, and the Qblox compiler
  keeps it in registers. In Python, Go and C too.
- A transmon of the twin's chip takes a `residual_population`: the population of |1> its bath leaves it
  in. A run starts it there, and it relaxes there in its `t1`.
- A transmon of the twin's chip takes a `frequency_drift`: its frequency takes a step of a random walk as each
  run starts, over the time the chip played.
- A twin's wiring takes `crosstalk`: a drive line that also reaches another transmon, with a gain and a phase.
- Qblox compiler: `rf_output_on: "auto"`, `mix_lo: false`, `downconverter_freq`, `crosstalk`, software
  `distortion_corrections` (`scipy.signal.lfilter` and `sosfilt`), and the `nearest`, `zero`, `slinear`,
  `quadratic` and `cubic` interpolations of a `NumericalPulse`, compiled as `qblox-scheduler` does. Where it
  scales equal pulses more than once or drops a phase or path Q, qrace-control does not.
- The `Cluster` driver of `qblox-instruments` connects to the emulated cluster and runs sequences on it, and
  so on the twin: `--module-ports` of `qrace-control-emulator qblox` and `qrace-twin`, or
  `ClusterEmulator::open_module_ports`, listens on port 25000 plus its slot for each module. The emulator
  also lists its modules, gives its system status and the maximum output attenuation, gives back waveforms
  and weights, clears the flags of a sequencer, and keeps marker inversion, the external trigger input, the
  LED brightness and the predistortion filters, so a snapshot of a cluster of QCM and QRM modules leaves no
  error. Nor does one of a QTM: the emulator keeps the settings of its quads, and its inputs read low.
- The `InstrumentCoordinator` of `qblox-scheduler` runs schedules on the emulated cluster and on the twin,
  through that driver.
- The twin is compared with tergite-twin's own cluster on whole programs: a Rabi oscillation, a T1 decay and
  a Ramsey fringe.
- An OpenQASM `if` in a box, or in a gate with a duration, is converted on a bit that was measured outside it
  or in another.
- An OpenQASM `if` in another, a `switch` and a condition with `&&` or `||` are converted whenever what they
  come to is one of the six things a cluster plays on, such as the `default` beside `case 0` and `case 3` of
  two bits.

### Changed

- JavaScript: long calls run on threads of their own, max(4, processors) of them at once, and a handle is freed off the
  event loop. They ran on Node's pool, where one that waited for a handle held a thread, so `UV_THREADPOOL_SIZE` no
  longer matters.
- `qrace-control-ffi`: `qrace_control_operation_gate` takes an `QraceControlGate`, and the two functions of a module parameter an
  `QraceControlModuleParameter`, where they took a `uint32_t` and refused a number that names none: a caller must now give a
  value of the enum. C compiles as before; C++ and cgo need a cast from a number, and Rust the variant itself.
- C#: the generated layers, `QraceControl.Generated` and `QraceTwin.Generated`, are internal. A program could build on
  them, and break when they changed.
- Java: the generated layers are internal, as `qrace.control.QraceControlLayer` and `qrace.control.QraceTwinLayer`. The packages
  `qrace.control.generated` and `qrace.twin.generated` are gone, which a program on the class path could build on.
- The C ABI lets several threads read one device configuration, hardware configuration, cluster instructions, chip or
  wiring at the same time. Before, its reference asked for one thread at a time, though nothing changes them.
- The crates are grouped by what they are for: `crates/interface` (the Rust API and the C ABI),
  `crates/compiler` (the parser and the schedule), `crates/instruments` (Qblox, the SPI rack),
  `crates/libs` (the error type) and `crates/twin` (the emulator, the twin and its C ABI). The
  crates keep their names; the headers moved to `crates/interface/c/include` and
  `crates/twin/c/include`.
- `qrace_control.h` declares the operations and the schedule builder in a different order. The
  declarations themselves are unchanged.
- `DESIGN.md` and `ROADMAP.md` moved to `docs/src/design.md` and `docs/src/roadmap.md`.
- `Port` of the emulator has a `cluster`, and `Wiring::get_modules` of the twin takes the cluster's name.
- An OpenQASM `for` over a range whose passes differ only in what such a loop can step is converted to one,
  instead of written out, so that a long sweep is a short program. `ConversionOptions.loop_strategy`
  `unrolled` writes every loop out.
- Rust: `PulseOperation` has a variant `SteppedOperation`.
- A power that is not a whole number of gates on two qubits, such as `pow(0.5) @ swap`, is converted by a KAK
  decomposition to at most three `CNOT`, as few as its matrix takes, instead of gates with controls: the root
  of a `swap` is three `CNOT` instead of eight. With a further control it is converted as before.
- Rust: `rf_output_on`, `crosstalk` and `distortion_corrections` of `HardwareConfig` are typed.
- A twin's `flux_phase_bins` also rounds the phase between two drive lines of a cell whose coupler plays, so that
  shots whose lines' phases differ are played once for each bin: 20 CZs with barriers take 12 ms a shot on a
  first run instead of 17.

### Fixed

- SPI rack: a serial port is free again once its connection is closed. On Linux it stayed in use for as long as another
  program had it open, as the emulated rack does, and a second connection said only that the port could not be opened.
- `qrace-control-emulator`: an emulated SPI rack takes a new client on Linux after one that was killed. It had to be started
  again.
- Python: `Sequence.from_json` and `from_file` refuse a name that is given twice. The last one was taken without a word,
  so that another waveform could play.
- `qrace-control`: `qasm::format` keeps an `else` whose braces hold only a comment, with the comment in it. It left the
  `else` out and moved the comment after the closing brace.
- `bindings/r`: the package names nobody but its authors. It had the login name of whoever built it.
- `bindings/cpp`, `bindings/dart`, `bindings/swift`: the archive of the package names no user or group, and one packed on
  macOS has the files of the package alone. It had the login name of whoever built it, and a file `._name` beside each.
- The Go layer refuses a closed handle at once. A call on one that another call still used was refused only once that
  call was done.
- The Go layer takes a status that the C header declares only as `enum Name`. The layer of an ABI without a `typedef` for
  it did not compile.
- The Dart layer's structs import its enums only where one of them has an enum, and its functions no longer import
  `dart:async`. Dart warned of both.
- The R layer refuses a date, and any other value with a class, where the library takes a number, and `compile_program`
  refuses it as an input. Before, it read the number that R holds the value as, so `as.Date('1970-01-02')` was 1.
- `bindings/r`: the package passes `R CMD check`, which stopped as the archive named no author and no maintainer.
- The Ruby layer refuses a text where the library takes a number that need not be whole. Before, it read `'0.5'` as 0.5.
- The Swift layer declares an array of structs or enums that a function gives with the type of C. Before, the layer of an
  ABI with such a function, as that of qrace is, did not compile.
- A wait for a cluster or an SPI rack times out in a process that is sent signals over and over, as one that is profiled
  is. Before, each signal started the timeout again, so that the wait never ended.
- The packages for Python, C#, Java and JavaScript hold the `NOTICE` file, with the licence of the code of
  qblox-scheduler that the library is derived from, and the wheel holds our own licence too. Before, they left it out,
  and that licence asks for it beside a built library.
- No program overflows the stack and aborts the process: not one whose subroutines, calibrations,
  gate definitions, blocks and includes nest in one another, nor gate definitions that come to use
  one another.
- The time converting takes no longer grows exponentially with boxes inside one another in a
  program that has a stretch: a box with no stretch to solve is converted once. It no longer grows
  with the square of the passes of a loop that has a box with a stretch.
- `max_operations` counts the operations of boxes and of what is around them as they are written,
  not only when the program is converted.
- `complex[complex[...]]` types nested without end no longer overflow the stack of the parser,
  which refuses them.
- An emulated sequencer with `sync_en` whose program has a `wait_sync` waits for every armed one with
  `sync_en` to be started, so that sequencers started one by one, with states read in between, play together.
- A conditional no longer counts a result sent less than 364 ns before the acquisition it plays on
  starts, such as that of the measurement before it or of the last one of the repetition before: the
  count of triggers is set back once it has been counted. A program where that takes other timing is
  `InvalidInput`.

## [2026.12.0] - 2026-12-22

### Added

- Releases: a `v*` tag publishes the Python wheel and the C libraries as a GitLab release, and on GitHub as a
  GitHub release with macOS builds too.
- Schedules are built in code from typed operations: `qrace.control.ScheduleBuilder` and `qrace.control.operations` in
  Python, `schedule.Builder` and a struct for each operation in Go, `qrace_control_operation_*` and
  `qrace_control_schedule_builder_*` in C. Rust checks each operation when made, its placement when added and the
  schedule when built.
- Go: `schedule.NewDeviceConfig(name, strategy)` makes a device configuration of no qubits, with
  `schedule.ASAP` or `schedule.ALAP`.
- As late as possible, a schedule that places an operation against one before it, as a converted program does,
  is compiled in order instead of refused: timed as soon as possible, then each operation moved as late as what
  is placed after it allows, the last on each qubit ending with the schedule, as in qiskit's ALAP. A placement
  that names `ref_pt_new` is kept, its two operations moving as one. A schedule placed against the next
  operation is read as before; one that mixes the two is `Unsupported`.
- Python: every type is qrace-control's own Rust type as a frozen class, so one source of truth: the twin's
  `Chip`, `Transmon`, `Resonator`, `Coupler`, `Wiring`, `Connector`, `Feedline`, `FluxLine` and
  `BiasLine`; a cluster's `Sequence`, `Waveform`, `AcquisitionSpec`, `Identity`, `Module`,
  `SequencerStatus`, `Acquisition`, `AcquisitionResult` and the classes in them; the SPI rack's `Ramp`.
  Each is made by keyword and checked by Rust when made, read (`from_dict`, `from_toml`, `from_json`,
  `from_yaml`, `from_file`) or `replace`d: a wrong Python type or an unknown keyword is a `TypeError`, a
  value Rust refuses or anything wrong in what is read a `QraceControlError` of the kind `INVALID_INPUT`.
  Records, documents, enums and `QraceControlError` pickle and copy, and equal values hash alike.
- Python: `HardwareConfig`, `DeviceConfig`, `Schedule`, `TimedSchedule`, `ClusterInstructions` and
  `CompiledInstructions` are documents read and checked once, by `from_dict`, `from_json`, `from_file` (and
  `from_yaml` for the configurations). `DeviceConfig(name=...)` makes a device of no qubits;
  `Schedule` and `TimedSchedule` have `repetitions` and `with_repetitions`, `TimedSchedule` has
  `duration` and `operations`, `convert_to_schedule` takes `repetitions`, and
  `CompiledInstructions.clusters` gives the same objects on each access.
- Python: enums are `enum.Enum` classes made from the Rust ones: `ErrorKind`, `ModuleParameter`,
  `SequencerState`, `SequencerStatuses`, `AcquisitionProtocol`, `BinMode`, `SpiModuleType`, `Span`,
  `PhaseDirection`, `ModuleType` and `SchedulingStrategy`.
- C ABI and Go: configurations, schedules, instructions, chips and wirings are handles, not text. Each
  is read once by `qrace_control_X_read(text, QraceControlFormat, &handle)`, checked fully there, and freed by
  `qrace_control_X_free`; compile functions take and return handles, the cluster's run functions take an
  `QraceControlClusterInstructions`, and `qrace_twin_start` takes chip and wiring handles and an `QraceTwinOptions`.
  `QraceControlFormat` is one enum in both headers. Go's documents hold the library's handle, and its
  `ClusterInstructions` is passed to `Prepare`, `Start`, `WaitDone` and `GetResults` as it is; the typed
  struct is `ClusterView`, from `View()`, and `NewClusterInstructions(view)` makes checked instructions
  of one. New in C: `qrace_control_compiled_instructions_get_cluster`, `_get_names` and `_get_generic`.
- C ABI and Go: `qrace_control_qblox_get_results` returns an `QraceControlResults`, read as arrays with
  `qrace_control_results_get_count` and `qrace_control_results_get` (an `QraceControlAcquisitionResult` each, with
  `QraceControlAcquisitionProtocol`, `QraceControlBinMode` and `QraceControlValuesKind`), and as JSON with `qrace_control_results_to_json`.
  Getting 30,000 bins and a trace in Go takes 5.5 ms where its JSON took 97.
- Go: compiled-instruction fields that take a few names are typed (`ReferenceSource`, `ModuleType`,
  `BinMode`, `AcquisitionProtocol`, `LoCalibration`, `SidebandCalibration`, `TriggerCondition`,
  `TimeSource`, `TimeRef`, `ScopeTraceType`, `SequencerStatuses`, `SequencerStates`), and JSON from the
  library is read strictly.
- Qblox: `Sequence::check` refuses a program that is not ASCII, a name a cluster cannot hold and a
  waveform or weight sample outside -1 to 1, and `Cluster::upload_sequence` calls it first.
- Twin: a chip's `flux_phase_bins` rounds the carrier phase of a flux pulse to that many bins a turn
  and plays the pulse at a bin as one superoperator of its cell, its loss applied around each 20 ns,
  kept for the shots whose phases fall in the bin, as tergite-twin plays them at 64. A program of 20
  CZs between Hadamards then costs about 14 ms a shot on its first run at 1000 shots, where exact
  stepping costs 100, and a different program of the same CZs about as little. Rounding to 64 bins
  moves a population by about 1e-3 on that program (one draw in 400 reads another level); 256 less.
  The drives' phases are never rounded. Off by default, and for a cell of more than 24 states.
- Twin: `cargo bench -p qrace-twin --bench deep` runs a program of 20 CZs between Hadamards on the
  two-qubit simulated chip of tergite-backend, with and without barriers, twice each, and says what the
  first run and the second cost a shot.
- Twin: `cargo bench -p qrace-twin --bench shots` times qubit spectroscopy and a Rabi oscillation
  at 200 and at 1024 shots, and says what a point and a shot cost.
- Twin: the repetitions of a program are folded once they settle. A stretch between readings played on
  populations within 1e-10 of those it was last played on leaves what it left then, as it moves no
  population by more than the difference; each reading still draws anew. A CZ benchmark of a coupled
  pair whose coupler decays settles in about four repetitions, so its shots cost little more than four,
  and it draws what playing each shot draws.
- Twin: a flux pulse alone on its line takes each sample that repeats as a function of its carrier's
  phase, a Fourier sum within 1e-10 of stepping through it, so that a CZ plays in about 8 ms a shot
  where it took 160 and a CZ benchmark can be run on the twin. Two drives that overlap take each
  sample that repeats as a function of the second's phase against the first's.

- A coupler's `direct_coupling` in the twin: the exchange coupling between its transmons themselves, with
  which a chip cancels their ZZ where the coupler idles.
- Twin from other languages: `qrace-twin-ffi`, a C ABI that starts a twin from the text of its chip
  and its wiring, gives its addresses and stops it; `qrace.twin.Twin` in Python and package `twin`
  in Go. In Rust, `Twin::start_from_text` with `Options`.
- Twin: `Chip::parse` and `Wiring::parse` read text of a `Format`; `Wiring::get_modules` gives the
  modules the binary infers. Emulator: a `ModuleType` is parsed from its name.
- C ABI, Python and Go: `start_all_sequencers`, `stop_all_sequencers`, `delete_acquisition_data` and
  `store_scope_acquisition`, which only Rust had.
- Emulator: `Link::get_noise` and `Link::draw_normal`. A link gives the noise at an input as a level,
  and the emulator draws it once for an integrated value and once for each sample of the scope.
- Twin: `cargo bench -p qrace-twin` times a recalibration of a coupled pair at 1024 shots.
- Twin: couplers. A coupler's flux follows the current of its bias, from an S4g or a D5a of an
  emulated SPI rack, and the signal on its flux line. A parked coupler moves its transmons and their
  resonators and gives two driven transmons its static ZZ; one whose flux line plays is played with its
  transmons, so that a flux pulse can swap them, as in a CZ. Pulses that overlap, on one line or on
  lines of one cell, are played together. `Twin::start` starts the racks the wiring needs, and the
  binary takes `--rack NAME=PORT`.
- Emulator: `Outputs::is_played`, whether an output plays anything over a stretch.
- Twin: `qrace-twin` puts a chip of transmons and their resonators behind an emulated cluster. Drives
  turn a transmon of three levels, which relaxes and dephases between them; each acquisition on a
  feedline reads its transmons, and the readout comes back through their resonators with the cable's gain,
  delay and seeded noise. A transmon's `phase_direction` says which way a phase shift turns its drive.
  The chip and the wiring are TOML, JSON or YAML; `qrace-twin --chip --wiring` runs one.
- Emulator: the trigger network. A sequencer sends its thresholded results, or the triggers it counts
  with `acquire_ttl`, to an address; others count them with `set_latch_en` and `latch_rst`, and play on
  them with `set_cond`. A compiled `ConditionalOperation` is played on what was measured.
- Emulator: `acquire_ttl` counts the times an input rises above a threshold, into a bin or one bin
  after another.
- Emulator: a cluster plays what it is started. Every started sequencer of every module runs its
  program from one start; its outputs play its waveforms with its gains, offsets, NCO, local oscillator,
  attenuation and markers; its inputs acquire, demodulate, integrate or weigh, threshold and bin, and its
  scope records. A wait shorter than 4 ns, or a waveform, weight, acquisition or bin that was not uploaded,
  stops a run with the status `ERROR` and the cluster's flag. Sequencers started one after another are
  played together. A program that is not played says why in its log.
- Emulator: cables, `--cable SLOT.OUTPUT=SLOT.INPUT[:GAIN[:DELAY]]`, take an output to an input; an input
  with none hears silence. A cable to what the cluster does not have is refused. `ClusterEmulator::set_link` puts any `Link` between them in Rust.
- Emulator: a cluster assembles an uploaded Q1 program as the assembler of `qblox-instruments` 1.4.2 does. It
  refuses an argument of the wrong kind or out of its range, a label that is missing or given twice, and a
  program longer than a sequencer holds: 16,384 instructions, or 12,288 on a QRM. The assembler log names each
  error with its line and column. Before, only the names of the instructions were checked.
- Emulator: `qrace-control-emulator q1asm <file>` prints what a program is assembled to, or the assembler's log.
  `qrace_control_emulator::qblox::q1asm` does the same in Rust.
- Qblox: the QTM. A port is wired to `digital_output_<n>` or `digital_input_<n>` of one, 0 to 7. A
  `MarkerPulse` sets an output, with a `fine_start_delay` and a `fine_end_delay`; `Timetag`, `TimetagTrace`,
  `TriggerCount`, `ThresholdedTriggerCount` and `Trace` acquire on an input, and a `ConditionalOperation`
  plays on a count. The hardware option `digitization_thresholds` sets the threshold of an input.
- Schedules: `Timestamp`, the moment that time tags with `time_ref: timestamp` are counted from.
- Qblox: results of a `Timetag` are times in nanoseconds, `AcquisitionValues::Times`, and those of a
  `TimetagTrace` a list of times for each window, `AcquisitionValues::TimeTraces`: lists of numbers in
  JSON and in Python, `Times` and `TimeTraces` in Go.
- Qblox: `get_io_channel_config`, `update_io_channel_config` and `get_io_channel_scope_data` read and set a
  channel of a QTM, in Rust, C, Python and Go; `is_timetag` tells whether a module is one.
- Emulator: a QTM, `--module 5=qtm`, with eight sequencers and eight channels.
- OpenQASM: an `if` on what is measured is played on a bit that is 0, on several bits (`c[0] && c[1]`,
  `c == 3`, `c[0] != c[1]`), with an `else`, in another `if`, and with a measurement in it. A `switch` on
  what is measured is an `if` for each case.
- OpenQASM: a subroutine takes bits as arguments, `def f(bit b, bit[2] r)`, and returns bits that are not a
  measurement, `return 1;`, `return b;`. A bit is given another bit that was measured into, `d = c;`, and
  is played on as that one is.
- OpenQASM: a subroutine is called in a gate definition and in the size of a register, of a type or of an
  array, and a gate in a gate definition is given a duration, `gate slow a { x[50ns] a; }`.
- OpenQASM: a part of an array is given to an array of its shape, `array[int, 3] row = grid[1];`,
  `grid[:, 0] = row[0:1];`, and an array is indexed with a set, `a[{0, 2}]`.
- OpenQASM: an `if` on a bit that was measured in a box or in a gate with a duration, after it; on a bit
  that a calibration captured with `capture_v2`, returned from a `defcal measure` or assigned to a bit; and on
  bits of which some were given a value, played on those that were measured into.
- OpenPulse: a `cal` and the body of a `defcal` declare bits and arrays, and `let` gives a port, a frame or a
  waveform another name.
- OpenQASM: an `input` is an array, given as a list with a list in it for each dimension after the first:
  `Input::Array` in Rust, a list in JSON, in Python and in Go.
- Schedules: a `ConditionalOperation` has `other_feedback_trigger_labels` and a `feedback_trigger_operator`
  (`or`, `nor`, `and`, `nand`, `xor`, `xnor`), which the Qblox compiler writes into `set_cond`.
- OpenQASM: a bit that is given a value is known while the program is converted, alone and in a register:
  `bit[4] c = "0101";`, `c[1] = 1;`, `if (c == 7)`. Bits are declared in a block and in a subroutine, and a
  bit of an `int` or a `uint` is read and given a value, `n[0] = 1;`. `bit(value)` casts to a bit.
- SPI rack: a ramp is stopped from another thread, by `SpiRack::get_ramp_control` in Rust,
  `qrace_control_spi_rack_get_ramp_control` in C, `stop_ramp` in Python and `StopRamp` in Go, with `is_ramping` beside
  each. The call that ramps fails with the new error kind `Stopped`, and the DAC stays at the step it is on.
  In Python, Ctrl-C stops a ramp and raises `KeyboardInterrupt`.
- SPI rack: a port that starts with `socket://` is a TCP socket, and `qrace-control-emulator spirack --tcp-port`
  serves the emulated rack on one. It is what the emulator is on where there is no pseudo-terminal, as on
  Windows.

- Loops that the instrument runs: a `LoopOperation` with the strategy `realtime` is one operation of
  the timed schedule and a loop in the programs of the cluster, with the results of the loop written out.
- Real mode on a real output: a clock that is modulated, and a pulse or an offset on path Q, compile for one.
- Real inputs of a QRM: `real_input_0` and `real_input_1` in the connectivity, and an `input_gain` of one number.
- External local oscillators: a port wired through an `IQMixer` to a baseband module is modulated at what
  is left of its clock below its `LocalOscillator`, whose frequency and power are compiled under `generic`.
- Automatic mixer calibration: `auto_lo_cal` and `auto_sideband_cal` in `mixer_corrections` have an RF
  module calibrate its mixers as it is prepared, and `Cluster::calibrate_lo` and
  `Cluster::calibrate_sidebands` at once. The emulator notes the calibrations it is told to do.
- A `ConditionalOperation` in a loop that the instrument runs, on a result acquired in the same pass.
- An acquisition in a `ConditionalOperation`, acquired on the condition, and a `ConditionalOperation` on a
  count of triggers: a `ThresholdedTriggerCount` with a `feedback_trigger_label`.
- Digital outputs: `digital_output_<n>` in the connectivity, and `MarkerPulse`, which holds the marker of
  its port high.
- Counting triggers on a real input of a QRM: `TriggerCount`, `TriggerCountDistribution` and
  `ThresholdedTriggerCount` compile and run, with the hardware option `ttl_acq_threshold`. Results are counts,
  0 or 1 for a thresholded count, and `counts` with their `occurrences` for a distribution.
- The Qblox compiler adds pulses that overlap on one port and clock to one another.
- The Qblox compiler plays a ramp longer than 2 µs in parts, by a loop in the program.
- Conditional playback: `ConditionalOperation` plays its body only if the last measurement with its
  `feedback_trigger_label` came to 1, and `ConditionalReset` reads a qubit out and puts it in its ground
  state. The Qblox compiler sends results over the cluster's trigger network.
- OpenQASM 3: an `if` on one measured bit, as in `if (c[0]) { x q; }`, is played by the cluster.
- The acquisitions `TriggerCount`, `TriggerCountDistribution`, `ThresholdedTriggerCount`, `Timetag` and
  `TimetagTrace` in schedules and timed schedules.
- `LoopOperation`, and `repetitions` of a schedule inside a schedule: the body pass after pass, written out
  in the timed schedule.
- The scheduling strategy `alap` of a device configuration: each operation as late as possible.
- `join_bits` joins the bits of a register into one number for each repetition, from the results of a run:
  `qrace_control_qblox_join_bits` in C, `qrace.control.qblox.join_bits` in Python and `qblox.JoinBits` in Go.
- The gates that only `qelib1.inc` has: `u`, `u0`, `sxdg`, `cu1`, `cu3`, `csx`, `rxx`, `rzz`, `rccx`, `rc3x`,
  `c3x`, `c3sqrtx` and `c4x`. A program that includes `stdgates.inc` alone may define one.
- `pow` with an exponent that is not a whole number, of gates on up to 5 qubits: `pow(0.5) @ swap`.
- OpenPulse: the waveforms `sine`, `sech`, `gaussian_square`, `sum` and `mix`, worked out sample by sample.
- OpenPulse: gates, `measure`, `reset`, `box`, `if`, `for`, `while`, `switch`, `let`, variables and calls of
  subroutines in a `cal` and in the body of a `defcal`. A `defcal` may be made of others.
- OpenPulse: arguments of a `defcal` of any type of a number, a `bool` or a `duration`.
- OpenPulse: `set_scale`, `shift_scale`, `get_scale` and `get_frequency`.
- OpenPulse: a gate in the body of a `gate`, and a gate with a modifier that is another gate by name, such as
  `ctrl @ x` or `pow(2) @ x`, is done by its `defcal`.
- Schedules: `SetClockPhase` sets the phase of a clock; compiling for a device makes it the shift from the
  phase the clock has by then.
- OpenQASM 3: a `box` and a gate with a duration, as a schedule of that length inside the schedule, and the
  unit `dt`, whose length is given with the program as `time_step`.
- Schedules: an inner schedule may be given a `duration`.
- OpenQASM 3: arrays of up to seven dimensions, their elements, a `for` over an array or a part of one,
  `sizeof`, and `readonly` and `mutable` arrays as arguments of a subroutine.
- OpenQASM 3: a call of a subroutine anywhere in an expression, as in `rx(f(1) * pi) q[g(0)];`, and `~`.
- OpenQASM 3: `input` values and the files a program includes, given when it is converted or compiled:
  `compile_with` and `convert_to_schedule_with` in Rust, `inputs` and `includes` in Python,
  `CompileProgramWith` and `ConvertToScheduleWith` in Go, `qrace_control_compile_with` and
  `qrace_control_convert_to_schedule_with` in C. `output` of bits declares them.
- OpenQASM 3: subroutines, with arguments that are numbers, qubits and registers, `return` of a value, and
  `return measure` into the bits a call is assigned to.
- OpenQASM 3: variables of type `float`, `angle`, `int`, `uint`, `bool` and `duration`, assignments, `while`,
  `switch`, `break`, `continue` and `let`. They are worked out while the program is converted.
- OpenQASM 3: `true`, `false`, comparisons, `!`, `&&`, `||`, `&`, `|`, `^`, `<<` and `>>` in an expression,
  and casts to and from `bool`.
- `for` loops over ranges and sets, and `if` on conditions of constants, in a program: they are worked out
  while the program is converted.
- The settings of a cluster from Python, Go and C, as Rust has them: the reference source, the parameters of a
  module, the configuration and the channel maps of a sequencer, and the configuration of a scope.
- The line and the column of an error in a program are fields of the error: `position` in Rust, `line` and
  `column` in Python, `Line` and `Column` in Go, `qrace_control_last_error_line()` and `qrace_control_last_error_column()` in C.
- `cal` and `defcal` of a program are converted to pulses: frames, the waveforms `constant`, `gaussian`, `drag`
  and lists of samples, `play`, phase and frequency calls, `delay` and `barrier` on frames, and `capture_v1`,
  `capture_v2` and `capture_v3`. A gate, a `measure` or a `reset` is done by the `defcal` that fits it best.
- The bodies of `cal` and `defcal` are parsed into statements, with the OpenPulse types `port`,
  `frame` and `waveform`, as the `openpulse` reference parser gives them. They were kept as text.
- `CZ` and `CNOT` gates in a schedule, compiled over an edge of the device configuration: a square pulse on the
  parent's flux line and a phase correction on each qubit. A `CNOT` is the `CZ` between Hadamards on its target.
- `timing_constraints` on an operation of a schedule: more places it may go, of which it takes the latest.
- OpenQASM 3: `cz` and `cx` are converted, on two qubits or on each pair of two registers.
- OpenQASM 3: gate definitions, the gate modifiers `inv`, `pow`, `ctrl` and `negctrl`, and the other gates on
  several qubits of `stdgates.inc`: `cy`, `ch`, `cp`, `cphase`, `crx`, `cry`, `crz`, `cu`, `swap`, `ccx` and
  `cswap`.
- `run_two_qubits` examples in Rust, Python and Go: set the flux biases on an SPI rack, then run a program on
  two qubits.
- The Qblox compiler takes `real_output_<n>` channels of baseband modules, for flux lines.
- `qrace-control-spirack`: set and read the currents of S4g modules and the voltages of D5a modules of a Qblox SPI
  rack, with spans and ramps, in the bytes `spirack` and `qblox-instruments` send.
- `qrace_control_spi_rack_*` in the C ABI, `qrace.control.spirack.SpiRack` in the Python wrapper and the `spirack` package in
  the Go wrapper.
- `qrace-control-emulator spirack`: an emulated SPI rack on a pseudo-terminal.
- `set_spi_rack` example in Rust, Python and Go.
- `qrace-control-schedule`: the schedule, with gates, pulse-level operations and schedules inside it, each placed
  against another.
- `qrace-control-schedule`: `QuantumDevice`, the device configuration with its transmon elements, read from the
  JSON or YAML `qblox-scheduler` writes.
- `compile_to_device`: compile a schedule into a timed schedule that matches `qblox-scheduler`'s.
- `qrace_control_compile_to_device` in the C ABI, `qrace.control.compile_to_device` in the Python wrapper and
  `schedule.CompileToDevice` in the Go wrapper.
- The `run_schedule` examples take a device configuration, and then a schedule of gates.
- `convert_to_schedule`: convert an OpenQASM 3 program of gates on single qubits to a schedule, with a
  measurement into a bit kept for every repetition under the bit's name.
- `qrace_control::compile`, `qrace_control_compile`, `qrace.control.compile` and `qblox.CompileProgram`: compile a program to
  instructions in one call. `qrace_control_qasm_parse` and `qrace_control_convert_to_schedule`, `qrace.control.parse` and
  `qrace.control.convert_to_schedule`, and `qasm.Parse` and `qasm.ConvertToSchedule` are its first two stages.
- `run_program` examples.
- `qrace-control-qasm`: a hand-written OpenQASM 3 parser. `parse` gives the syntax tree `openqasm3`, the Python
  reference parser, gives, and an error that names its line and column.
- Design, roadmap and contribution guide.
- Documentation site in `docs/`, published once per version.
- `qrace_control::qblox::Cluster`: connect to a Qblox cluster, upload a sequence, arm, start and stop a
  sequencer, read its status and fetch its acquisitions.
- `qrace-control-emulator`: an emulated Qblox cluster that answers SCPI on a local port.
- `run_sequence` example.
- C ABI for the Qblox transport, `qrace-control-ffi`, with its header `include/qrace_control.h`.
- Python wrapper in `bindings/python`.
- Go wrapper in `bindings/go`.
- `qrace-control-schedule`: the timed schedule, with pulses, clock phase and frequency changes, voltage
  offsets and acquisitions.
- `qrace_control::qblox::HardwareConfig`: the hardware configuration, read from JSON or YAML.
- `Cluster` calls that set and read module parameters, sequencer configuration, channel maps and the
  scope configuration.
- `qrace_control::qblox::compile`: compile a timed schedule into Q1ASM programs, waveforms, weights and
  settings that match `qblox-scheduler`'s.
- `Cluster::prepare`, `start` and `wait_done`: run compiled instructions on a cluster.
- `Cluster` calls that start and stop all sequencers, clear acquired data and store a recorded trace.
- `qrace_control::schedule`: the timed schedule, re-exported.
- `qrace_control_qblox_compile`, `qrace_control_qblox_prepare`, `qrace_control_qblox_start` and `qrace_control_qblox_wait_done` in the C ABI.
- `qrace.control.qblox.compile` and `Cluster.prepare`, `start` and `wait_done` in the Python wrapper.
- `qblox.Compile` and `Cluster.Prepare`, `Start` and `WaitDone` in the Go wrapper.
- `run_schedule` example in Rust, Python and Go.
- `ErrorKind.String` in the Go wrapper.
- `Cluster::get_results`, `qrace_control_qblox_get_results`, `Cluster.get_results` and `Cluster.GetResults`: what a run
  measured, by acquisition label, as IQ points or thresholded values.

### Changed

- Reading a schedule checks each of its operations (qubits, durations, ports, clocks, samples, loop
  repetitions, conditional labels) and that every label an operation is placed against exists: a wrong one
  fails where it is read, naming the operation, not when it is compiled.
- C ABI and Go: sequences, sequencer status, acquisitions, channel maps, cluster identity and modules,
  compiled-instruction names, module parameters, SPI module types and spans, and the twin's chip, wiring and
  addresses cross as typed structs and handles, not JSON. Go's `qblox.NewSequence` makes a checked
  `Sequence`, program inputs are `qasm.Input` values, and `ModuleParameter` is a number, 0 refused.
- Removed: Go's `NewHardwareConfig`, `NewSchedule` and `NewTimedSchedule`, which took any value that
  marshals to JSON, and `NewDeviceConfig(value)`; in C, `qrace_control_conversion_options_read` and `_to_json`,
  `qrace_control_results_to_json` and `qrace_control_compiled_instructions_get_names`.
- Twin: a stretch between readings is kept for each dressed state it is played on, and played on a mixture as
  the sum over its states, in place of folding populations that settle. A program repeating its pulses costs a
  play for each state its readings find (a recalibration about 15% more), and a run played again replays a shot
  unless the reading before it found the same state.
- The OpenQASM converter names `ref_pt_new` for an operation of a `cal` or `defcal` placed against another of
  it, so that a calibration's pulses keep their times as late as possible, and does the same for the
  measurements of a register; a conditional is placed against what it follows by `ref_op`. Times as soon as
  possible do not change.
- Breaking: Python and Go take and return the types above, not dicts, JSON or YAML text: `compile`,
  `compile_to_device`, `compile_program`, `convert_to_schedule`, the twin's `start` (Python:
  `Twin.start(chip, wiring, ...)`; Go: `twin.Start(chip, wiring, Options)`), and a cluster's calls,
  whose `Cluster.connect` is the only constructor. Go's `Parse...` functions take an
  `qrace.control.Format`. Python's `QraceControlError.kind` is an `ErrorKind`, `Cluster.set_module_parameter`
  takes a `ModuleParameter`, and `SpiRack.set_ramp(module, dac, Ramp(rate=..., max_step=...))` takes a
  `Ramp`. What stays a dict is the instrument's own open-ended JSON: the sequencer, scope and IO
  channel configurations and their changes.
- Removed: Python's `qrace.control.parse` and `qrace.twin.TextFormat`; Go's `qasm.Options.JSON`; in C,
  the text-taking `qrace_control_compile_with` and `qrace_control_convert_to_schedule_with`, and the twin's
  `QRACE_TWIN_FORMAT_*`.

### Fixed

- Twin: a reading leaves the shot in the state it finds, so transmons played together keep their correlation
  when read one after the other: a Bell pair whose qubits are read apart, on one feedline or two, reads 00 or
  11, where it read all four alike.
- Twin: a reading leaves the shot as a projective measurement does, its density matrix projected onto the
  dressed states of the levels found, so a transmon not read keeps its superposition, and its entanglement
  with others, through a reading of one it is played with, where it lost it. A coupler is still left in its
  level. A stretch between readings is kept for each operator |k><l| of dressed states it is played on, and
  the wait before its first pulse is played apart, a shot going on from what it leaves, most often the
  ground state: programs cost about as before, and a program played again far less (20 CZs: 6 ms a shot
  on the second run, from 63).
- A hardware configuration and a schedule are checked when read, not only when compiled: a module
  outside slots 1 to 20, an `interm_freq` beyond ±500 MHz, an `lo_freq`, attenuation or latency out of
  range, a schedule run 0 times or a time that is not a number is an `invalid_input` error.
- Twin: a resonator with no dispersive shift, a coupler with an anharmonicity of 0 or more, a coupling
  or a `flux_per_amplitude` of 0, and a connector of no cluster or off slots 1 to 20 are refused, as
  each is a value left out rather than one a chip has.
- Twin: when a sample is taken as a function of its phase no longer depends on the machine's cores,
  so a seeded twin reads the same on any machine, and the folded flux pulses a cell keeps are bounded
  to 1 GiB.
- Twin: a new program with many CZs costs about a third as much on its first run. Sample tables are
  built on all cores and sooner (a sample's table is taken after 16 sightings), a table's Fourier fit and sums keep only the coefficients above 1e-14, and a step through a
  sample no longer clones its unitary, folds a chunk against the identity or allocates for each block
  of a state. On the 20-CZ program of tergite-backend's two-qubit chip, 100 shots take 15 s where they
  took 39 s, and a shot whose phases have not run before takes about 100 ms where it took 180. Readings
  are unchanged. A shot is still played sample by sample while its phases are new, so a first run costs
  more than a settled one, which replays what it has played.

- A readout module none of whose ports in use is wired to an input reads each port on a complex output
  through its first complex input, as qblox-scheduler does for hardware configs that wire only the
  readout's output. Its acquisitions read nothing before.

- Twin and emulator: a settled shot costs a third of what it did, about 20 µs where it took 75 on a
  readout of a microsecond. The emulator keeps the envelope of a segment by what decides it, as a
  program's repetitions play the same waveforms at other times; the twin keys a stretch by a digest of
  its pulse samples, taken a run at a time, instead of a list of their bits it hashed each shot, and
  works out a feedline's tones and the readout's peak once and without copies. The readings are
  identical, noise included. A shot still costs its own readout, so 1024 shots cost about 4.8 times 200.
- Twin: an acquisition reads only the transmons on its feedline whose resonators its tones tell
  apart in their levels. A readout of one transmon no longer measures the others on its feedline.
- Twin: the benchmark's filter takes a name in any case, and one that matches nothing says so.

- Cluster: a waveform, weight or acquisition name with a control character is refused; a newline
  broke the connection. Go: text with a zero byte is refused, where C cut it short. Arming a sequencer
  is no longer said to clear its acquisitions, which it keeps.
- Twin: a bias the racks do not have is refused before any instrument starts, an `idn` with a control
  character and a `--rack` given twice are refused, and Python's options out of range raise
  `QraceControlError`. In Go, `Stop` on nil does nothing, and a twin is stopped once nothing refers to it.

- Twin: a cell keeps three excitations, so three coupled transmons excited at once read so, where a
  cell of four or five modes kept two; one of more than three transmons is refused.
- Twin: what a run cannot play is in the cluster's error queue, once, where it was printed for each
  reading. Emulator: `Link::take_errors`.
- Twin: a bias at a rack address outside 1 to 15, two biases on one output, a D5a resistance that is
  not finite, two couplers on one pair of transmons, a coupler of more than two transmons or
  couplings, and a `--rack` the wiring does not name are refused, before any instrument starts.

- Emulator and twin: a run plays about ten times faster. An offset made all of a stretch it was set in
  play, where only its pulse did; the scope received each acquisition anew; and every sample drew its
  own noise and turned its own carrier. A recalibration of a coupled pair takes 22 s where it took 242 s.
- Twin: a chip or wiring with a value that is not a number, a transmon with an anharmonicity of 0 or above, two lines on one
  output, or a module outside slots 1 to 20 is refused.
- Qblox: all eight channels of a QTM are used in one schedule; more than six ports were refused. A `Trace` on
  a port of a QTM with another acquisition on that port is `InvalidInput`: two traces were compiled, and
  both read the same scope. A `ThresholdedTriggerCount` on a QTM that nothing plays on keeps its threshold
  in the settings. `update_io_channel_config` with no changes still checks the module and the channel.
- OpenQASM: `~` of a measured register in an `if` holds when any of its bits is 0, as the bits turned over
  do; it was converted as `!`, which holds when all are 0.
- OpenPulse: a bit of a calibration is declared with what is captured into it, `bit b = capture_v2(...);`,
  which was refused with a message about the frame. A `switch` in a gate definition is `Unsupported`, as a
  `for`, a `while` and an `if` there are.
- A ramp longer than 2 µs that leaves 1 to 3 ns for its last part is refused as that, and not as a pulse
  the schedule does not have. Refusals of the Qblox compiler no longer point a timed schedule at a `strategy`
  or a `Measure`, which it has none of, and a `pass_duration` under a nanosecond is refused as the
  documentation says.
- Python: Ctrl-C stops a ramp of the SPI rack when the main thread waits for it in another call on the
  rack, `close` among them, which waited for the ramp to end and held the interpreter in `close`.
- A sequencer's program is refused by its count of instructions, with the `nop`s it gets and without
  labels and empty lines, which were counted and the `nop`s were not.
- A message names a protocol as `qblox-scheduler` does: `SSBIntegrationComplex`, not `SsbIntegrationComplex`.
- The messages for a `ConditionalOperation` with no result to play on, and for two
  `feedback_trigger_label` on one port and clock, say what to do.
- The documentation says what `qblox-scheduler` does as late as possible, that a bit measured in a `box`
  without a duration is played on, and what a sequencer's program holds.
- The principal power of a gate with a phase of half a turn is the same however the gate is written:
  `pow(0.5) @ p(-pi)` is `pow(0.5) @ z`, and the root of a gate that is minus one on every state is a phase,
  not a `Z`.
- A gate that does nothing, such as `cp(2*pi)`, no longer leaves a rotation by some 1e-14 degrees.
- Many uses of a gate that has a `defcal` take as long as as many gates. Each waited for every use before it:
  10,000 took 20 s and 10 GB.
- All the waveforms of a program that are worked out sample by sample have at most 16,000,000 samples. A long
  one in a loop took gigabytes.
- A gate definition or a subroutine that the program uses does not see what a `cal` declared.
- `capture_v2` with a rotation and no threshold is `InvalidInput`.
- An `int` argument of a `defcal` takes a whole number written as a float, `g(2.0)`.
- `set_phase` to a whole turn from the phase a clock has is left out, and a shift is the shorter way round.
- `defcal g(true)` and `let` of a frame say what they take.
- A gate that is nothing, such as `id` or `rx(0)`, holds its qubit for the duration it is given, and puts its
  qubit in the box it is in: `id[100ns] q;` is a wait. The time was dropped.
- An `input` of a file that is included after the `end` of a program is one of its inputs.
- `input` and `include` in a block are refused whether or not the block is done. One in a case of a `switch`
  that was not taken, or in a block after `end`, was let through.
- A duration in `dt` that is too long for a number is `InvalidInput` where it is written. The schedule had an
  infinite duration.
- An error in the body of a `defcal` of an included file has the line and the column of the gate that uses it.
- A box of an included file is named with its file.
- In Python, `time_step=True` is a `TypeError`, and a time step that is not a number or is infinite is
  `InvalidInput` with the message of any other time step.
- A name that is called in an expression and is no function or subroutine is `InvalidInput`. It was
  `Unsupported`.
- An error in the body of a subroutine, a gate definition or a calibration of an included file says where in
  the file. It gave the line of the file as a line of the program.
- A call that returns a `bit`, used as a value, is `Unsupported` and says why. It was said to return no value.
- A name that is of nothing is `InvalidInput` with an index as without one, `zz[0]`. It was `Unsupported`.
- `sizeof` of an array in a calibration is refused: a calibration sees no arrays.
- A list in braces where none goes is `InvalidInput` and says so.
- A `defcal` argument or qubit named after a constant of the language, such as `euler`, is refused. Its body
  read the constant.
- An `int` or a `uint` input takes a whole number written as a float, `2.0`, in every language, and one past
  63 bits is said to be too large.
- An input value that is not a number, true or false is refused by the name of the input.
- `input` and `include` in a block on its own or in a `switch` are refused, as in a branch or a loop.
- An `input` after the `end` of a program is still an input of it.
- A file that includes itself is `InvalidInput`, said once. It was `Unsupported`, said 64 times.
- A call of what is no subroutine says so. It was `Unsupported` as an expression on its own.
- Checking 50,000 inputs took seconds.
- A name of a constant of the language, such as `pi` or `tau`, is refused where a program declares it. It
  was accepted and never read.
- A `<<` that goes past the bits of a whole number is refused. It wrapped around.
- A `cal` sees the constants of a program and not its variables, as a `defcal` does.
- A bit read as a value, as in `rx(c) q;`, is `Unsupported` and says why. It was said not to be declared.
- A name declared twice in one block is `InvalidInput` when it is an alias, too.
- OpenQASM 3: a gate with many controls is refused at once as more than 100,000 gates; it was worked out
  first, which took minutes and gigabytes.
- OpenQASM 3: `pow` with a float that is a whole number, `pow(3.0)`, is the gate that many times; a large
  one gave a wrong gate.
- OpenPulse: a `defcal measure` that returns no capture is refused where a qubit is measured by it; the
  measurement kept nothing and said nothing.
- OpenPulse: a capture that is kept nowhere is refused in a `defcal measure` too.
- OpenPulse: a `reset` or a `measure` of a register is one unit when a `defcal` does some of its qubits.
- OpenPulse: `set_scale`, `shift_scale`, `get_scale`, `get_phase` and `get_frequency` are `Unsupported`,
  not `InvalidInput`.
- OpenPulse: `@qrace.port` and `@qrace.clock` are refused where they say nothing, as is any other
  annotation that starts with `@qrace`.
- OpenPulse: the rotation of `capture_v2` is kept as 0° to 360°; a negative one was refused by the cluster.
- The parser gives an annotation in a calibration the keyword up to its first dot, and refuses an empty
  list there, as the reference does.
- Qblox: a pulse or an acquisition shorter than 4 ns with nothing after it, and two updates of a frequency
  less than 4 ns apart, are refused with what is wrong and what to do.

### Changed

- A `measure` with no bit that a `defcal measure` does averages the capture it returns over the
  repetitions, as one the device does: it kept every repetition, so a sweep of many shots filled a
  module's 3,000,000 bins.
- Twin: what a stretch between readings does to each dressed state is worked out once it has played as
  often as its cell has states, not on its second play, which cost as much as that many plays of a
  stretch that seldom repeats more.
- Emulator: a run measures its acquisitions the earliest first, across every sequencer, and calls
  `Link::start_run` as it starts.
- Emulator: a sequencer that waits on a condition measures what it played before it, where it measured
  silence. A run of conditionals takes as long as its shots, not their square, and a link is asked only
  for stretches in which something plays.
- Emulator: a program with `set_cond` on, or `acquire_ttl`, is played; it stopped at once before.
- Emulator: a started sequencer of a QRM acquires what reaches its inputs, silence if nothing is cabled to
  them, where its bins stayed empty before. A program that runs past its end, or into `illegal`, stops with
  the status `ERROR`.
- Emulator: a waveform or weight with a sample outside -1 to 1, or past the 16,384 samples a sequencer
  holds, is refused. `ClusterEmulator::set_next_bins` sets the bins of the next start only.
- The supported cluster firmware is 0.13.0 up to, not including, 3.0.0, as `qblox-instruments` states for its
  releases from 1.1.0 up. It was left open between that and what `qblox-scheduler` names.
- Qblox: a `Timetag`, a `TimetagTrace`, a digital input and a fine delay on a module that is not a QTM are
  `InvalidInput`, not `Unsupported`.
- Rust: `HardwareOptions.digitization_thresholds` is a map of `DigitizationThresholds`, not of JSON values;
  `SequencerSettings` has a `timetag` field; `AcquisitionValues` has the variants `Times` and `TimeTraces`;
  and `AcquisitionProtocol` has `Timetag` and `TimetagTrace`.
- Rust: `Input` has an `Array` variant, and is no longer `Copy`.
- Go: `qblox.Compile`, `CompileProgram` and `CompileProgramWith` return a `CompiledInstructions`, with the
  clusters in `Clusters` and the settings of external local oscillators in `Generic`, not a map of clusters.
- `CompiledInstructions` has a `generic` field, and is no longer only its clusters when read or written.

- A gate with several controls is as many `CNOT` as the square of its controls: 734 for eight, where it was
  6316. One statement is at most 100,000 gates, which was ten controls and is forty.
- What a statement with a modifier is worked out as is made shorter: gates on one qubit that follow one
  another are one `Rxy` and one `Rz`, and a `CNOT` or a `CZ` done twice is left out. `pow(0.5) @ x` is one
  `Rxy`. Gates a program writes one after the other stay as written.
- `inv @ sx` is `sxdg`, and so one `Rxy`.
- `set_phase` of a calibration is converted to `SetClockPhase`, and counts the shifts of the gates that the
  device configuration does. It was a `ShiftClockPhase` from what the calibrations alone had shifted the clock
  by.
- A variable that a `cal` declares may be given another value in a `cal`. It was a constant.
- In Rust, the `message` of an error no longer starts with its line and column; the error shown still does.
- A gate on a register is the gate on each of its qubits, which no longer wait for each other.
- Of several edges of a device configuration from one element to another, the one named
  `<parent>_<child>` is used, as in `qblox-scheduler`; if none is, the gate is refused.
- `compile` refuses a program that plays no pulse and measures nothing, such as one of delays only.
- The `run_two_qubits` examples reach the cluster before they set a flux bias, and put back the
  biases they set if a later one is refused.
- SPI rack: a rack takes one connection at a time; a second `connect` to its port fails with `Connection`.
- SPI rack: a set reads the DAC back and fails with `Protocol` if it did not take the value, as a set to an
  address with no module does.
- SPI rack: `set_ramp` refuses a rate that takes more than a day to cross the widest span of the module, and
  `connect` a timeout of 0. Span names are read in any case.
- SPI rack: a ramp takes the time its rate gives, however many steps it has, and a ramp to the step a DAC is
  on already returns at once.
- `qrace-control-emulator spirack` refuses an address outside 1 to 15, an address given twice and an empty firmware
  version as wrong arguments.
- OpenQASM 3: a statement starts as soon as every qubit and bit it is on is free, so statements on different
  qubits are done at the same time. A `barrier` makes qubits wait for each other; it changed nothing before.
- Python: a schedule or a configuration that is neither a dict nor text raises `TypeError`, not
  `QraceControlError`.
- A timed schedule with a number that is infinite, or not a number, is refused.
