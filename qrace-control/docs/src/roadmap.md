# Roadmap

What is left to do. Development is a series of prototypes, each more capable than the last. A prototype is
working software: it runs end to end, has automated tests, is shown working, and is tagged, so its documentation
stays available.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. The design the
prototypes grow into is in [the design](./design.md).

Prototype 20 waits for a real cluster and SPI rack. `rfqontrol-tuner`, a repository of its own, tests
on [the twin](./design.md#the-twin), from Rust or another language.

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

## Wrappers in other languages

The [wrapper generator](reference/bindgen.md) writes the low layer of C++, C#, Dart, Java, Ruby, Swift, R, and
JavaScript with TypeScript from the C ABI of rfqontrol and of the twin, and those of Go and Python for other
libraries. A low layer is the C ABI in the language, not what a user of the language is meant to call.
[JavaScript](reference/javascript.md), [C++](reference/cpp.md), [C#](reference/csharp.md),
[Java](reference/java.md), [Swift](reference/swift.md), [R](reference/r.md), [Dart](reference/dart.md) and
[Ruby](reference/ruby.md) have a wrapper over it, which compiles a program, runs it on a cluster and starts a twin.

- Hide the generated layer of the C# package, and of the Java package where it is not used as a module: every class
  of it is public, though no user is meant to call one.
- In all eight, what the Python wrapper has besides: schedules built in code, sequencers run one by one, SPI racks,
  the outputs of a program and the bits of a register joined, a chip made of values, and a twin of
  several clusters.
- Package each: NuGet, Maven and npm, with the library or the addon built for each system, so that a user
  installs a package and builds nothing. The npm package holds the addons of the system it is built on.
- Find the C++ package with CMake, as with pkg-config: the image has no CMake to test it with.
- Run the tests of the eight languages in CI, in the toolchain image. They are run by hand, and on
  linux/arm64 only: the image builds for linux/amd64 too, and no test has run in it there.
- Run the JavaScript layer on Bun and on Deno, which load Node-API addons. Neither is in the image.
- A way to ask the loaded library its version, in the generator and the C ABIs together. A low layer has
  the version of the source it was generated from as a constant, and cannot tell that it was given another
  library; the generator refuses a function named `<prefix>version`, whose name the constant has.
- Declare a parameter that takes an enum's value as that enum in the C ABI, where it is a `uint32_t` today,
  as the gate of `rfq_operation_gate` is: the layers then take the enum and not a number.
- In JavaScript, queue the calls on a handle and free it off the event loop. A long call that waits for a
  handle holds one of the few threads of Node's pool while it waits, and a handle that is closed or
  collected is freed on the event loop, however long the library takes to free it.
- A way to state in `bindings.toml` that a pointer must be given. The `map` of
  `rfq_qblox_set_channel_map` is a value that may be left out in every layer, and the library refuses it
  left out.
- Check the functions the generator read against those of the C header. It reads the source as it is
  written, so a function that a macro writes is left out of the wrappers without a word.
- An array of enums in C#, and a handle among several results in JavaScript: `abi.json` can say both, no ABI
  has either, and the generator refuses them for those languages.
- The Swift package by its address and version, with the libraries inside it: an XCFramework for macOS, and an
  artifact bundle for Linux. Swift takes a package that states where its libraries are by its folder only.
- The R package on macOS: it is built and tested on Linux only, as the image has the only R.
- The address of a maintainer in the R package, which R does not install a package without: it has one of
  `example.org`, until there is one to publish.
- The Dart package on macOS, whose scripts build it there and which no test has run on, and in a Flutter app, whose
  build must be told to put the libraries in.
- Build the libraries of the Dart package with a build hook, so that `dart build` puts them beside a program. A hook
  needs packages of pub.dev, and the package has none.
- The Ruby package on macOS, whose scripts build it there and which no test has run on.
- Feed the generator the C ABI of alqontrol and of `rfqontrol-tuner`, each from its own repository.

## Open questions

Answers these prototypes wait on. None is a prototype.

- Whether `qblox-applications`, which is not published, reads the transmon element as rfqontrol does. Its
  fields here are those of `qblox-scheduler`'s shipped example, and its gates those of `quantify-scheduler`'s
  transmon. Needed by prototype 20.
- Whether SPI rack settings need a configuration file; `qblox-scheduler` has none to follow. For now a program
  sets its rack itself, as `examples/run_two_qubits` does. Needed by prototype 20.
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

- What the [Qblox compiler](reference/qblox-compiler.md#not-supported-yet) lists as not supported
  yet and no prototype names: the QRC, the QSM and optical modulators.
- A `ConditionalOperation` on a result acquired outside the loop that the instrument runs it is in, a
  result to play on that is acquired in a conditional, and a loop in a conditional. Each turns on when a
  cluster counts a result and when it forgets one. The emulator plays what the documentation says of
  that; they wait for the conditional playback of prototype 20 to confirm it. A result acquired in a
  conditional is what an `if` on a bit that was measured into in an `if` on what is measured needs: where
  the bit was 0 or had no value before, no result is the value it keeps. A bit that was 1 or was measured
  before keeps what a cluster has no result for.
- The QTM in the emulator: its digital outputs, and time tags, counts and scope data of what reaches its
  inputs. It needs times finer than a nanosecond, and an input that turns volts into triggers, which the
  documentation of Qblox does not say enough about to emulate, and nothing in the twin sends to a
  QTM. Until then an emulated QTM keeps its settings and plays nothing.
- A condition, or those of an `if` in another, that is none of the six operators a cluster takes on a set of
  results, such as `a && !b`. A sequencer can invert what it counts at an address, which would make some of
  them one, but for all its conditionals at once.
- Play the mixer corrections of a sequencer, `corr_gain_ratio` and `corr_phase_offset_degree`, and the
  offsets of a module's outputs: the emulator keeps them and plays none, since how a cluster applies them is
  not published. With them, the twin's mixers could leak their local oscillator and play an image, which the
  corrections then cancel.
- Presto, only if IMP publishes its wire protocol: it is reached only through IMP's own Python package,
  which is not public, and rfqontrol does not depend on Python or on that package.
- Other controllers, reached over a published protocol with no Python or private package on the host. QICK
  fits, through a server of its own on the board; Tabor Proteus does not: a task table of stored segments,
  with no phase or frequency set per pulse and no sweep on the instrument, and a manual that is not to be
  used beyond operating and evaluating it.
