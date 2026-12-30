# Roadmap

What is left to do in all of qrace. The commit that finishes an item deletes it here, and one that finds or leaves a gap adds
it. How the parts work today is in the design of each: [SDK](./qrace-sdk/docs/src/design.md),
[control](./qrace-control/docs/src/design.md), [tuner](./qrace-tuner/docs/src/design.md),
[backend](./qrace-backend/docs/design.md).

## Where the packages stand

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

## 2. The languages and their packages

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

## 3. The SDK

- An alias (`let`) that joins bits a block declares with bits declared outside every block.
- Durations in `dt`, `stretch`, `durationof`, and a gate or a `box` with a duration, which depend on the device.
- Integers of more than 64 bits.
- A result that takes a server more than 30 seconds to begin to send is given up on, however large it is.

## 4. The cloud

- `qrace-ui`, its web pages, as a project of their own on its public API. Until then people sign in and make their tokens with
  a program or `curl`.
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
  conditional, and a loop in a conditional.
- A configuration file for the settings of an SPI rack. For now a program sets its rack itself.
- A condition that is none of the six operators a cluster takes on a set of results, such as `a && !b`.
- The QTM in the emulator, which needs times finer than a nanosecond and an input that turns volts into triggers.
- The mixer corrections of a sequencer and the offsets of a module's outputs, which the emulator keeps and does not play.
- Repetitions the twin works out once. Each shot costs bookkeeping in proportion to its samples: one chip's chain to
  `ramsey_correction` takes 185 s at 1024 shots and 37 s at 200.
- Other controllers with a published protocol and no private package. QICK fits, through a server on the board. Presto would
  if IMP published its protocol. Tabor Proteus does not: it has no phase or frequency set per pulse.

### The backend

- A delay or a barrier on a frame that is not calibrated leaves no operation, and the control library takes its name for a
  qubit's, so the backend converts such a circuit twice to have the pulse limits refuse it.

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
