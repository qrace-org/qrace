# Design

qrace-control turns an OpenQASM 3 program into the instructions a radio frequency (RF) controller runs, sends them,
and returns the results. It is a Rust library with a C ABI, so any language that can call C can use it, and no
Python runs at any point.

For Qblox hardware it replaces `qblox-scheduler`, `qblox-instruments` and `spirack` together. It keeps
qblox-scheduler's names and configuration files, so what is written for one works with the other.

This opens quantum control to languages other than Python. Libraries that work at the level of quantum
abstractions (Qiskit and the like) reach it through the OpenQASM 3 they already export, so none needs its own
adapter. Applications such as tergite-backend sit a level above and call it; qrace-control knows nothing of them.

Two things are built on it:

- **A digital twin**, in this repository: a chip behind emulated instruments, for tests. See
  [The twin](#the-twin).
- **`qrace-tuner`**, a component of its own: a calibration toolkit, a level above. See
  [qrace-tuner](#qrace-tuner).

![The parts of qrace-control](drawings/control.svg)

What is left to build is in [the roadmap](../../../ROADMAP.md).

## Scope

The long-term aim is every common controller (Qblox clusters, Qblox SPI racks, IMP's Presto, ...). The first
version covers:

- **An OpenQASM 3 subset**: gates, `measure`, `reset`, `delay`, `barrier`, classical registers, shots, and `cal`
  and `defcal` blocks in OpenPulse.
- **Qblox clusters**, on firmware 0.13.0 up to, not including, 3.0.0.
- **Qblox SPI racks**: currents and voltages on S4g and D5a modules.

It leaves out:

- **A loop on a measurement.** A cluster plays an `if` on a result within a shot; it does not loop on one.
- **Calibration itself.** qrace-control reads a device configuration; producing one is the caller's work, which
  `qrace-tuner` does.
- **Presto.** Its licence and wire protocol are not published, and it has no sequencer assembly, so it is a
  different model.

## Pipeline

```
OpenQASM 3 source
  │  parse
  ▼
syntax tree
  │  convert
  ▼
schedule                              gate-level and pulse-level operations
  │  compile to device                (uses: device configuration)
  ▼
timed schedule                        pulses and acquisitions only, each with its time
  │  compile to hardware              (uses: hardware configuration)
  ▼
compiled instructions                 for Qblox: one sequence per sequencer, plus settings
  │  run
  ▼
results
```

Each arrow is a function that can be called on its own. A caller that builds schedules itself starts at the
third; one that already has compiled instructions uses only the last.

## What each stage hands on

- **Syntax tree.** The shape of `openqasm3.ast` and `openpulse.ast`, the reference Python packages, so a program
  parses to the same tree in both.
- **Schedule.** Operations in order, at gate level or pulse level, mixed freely, as in qblox-scheduler. The gate
  operations are its gate library: `X`, `Y`, `Z`, `X90`, `Y90`, `Z90`, `H`, `S`, `SDagger`, `T`, `TDagger`, `Rxy`,
  `Rz`, `CZ`, `CNOT`, `Measure`, `Reset`. An OpenQASM gate outside it is decomposed into these. A `cal` or
  `defcal` body becomes pulse-level operations.
- **Timed schedule.** Pulses, phase and frequency changes, and acquisitions, each on a port and a clock and each
  with its absolute time. It names no instrument, so a later controller is compiled from the same schedule.
- **Compiled instructions.** Whatever one instrument needs. For a Qblox cluster: per sequencer, a Q1ASM program,
  waveforms, weights and acquisitions, and the module and sequencer settings.
- **Results.** Per acquisition label, the IQ values or the thresholded bits, as the measurement's acquisition
  protocol says.

## Names

Ports, clocks, operations and acquisition protocols carry qblox-scheduler's names.

- **Ports**: `q0:mw` (microwave), `q0:res` (readout), `q0:fl` (flux).
- **Clocks**: `q0.01`, `q0.12`, `q0.ro`; `cl0.baseband` and `digital` for signals with no carrier.
- **A port and clock together**: `q0:mw-q0.01`. An OpenPulse frame is one such pair.
- **Operations and acquisition protocols**: `DRAGPulse`, `SquarePulse`, `ShiftClockPhase`, `SetClockFrequency`,
  `IQIntegration`, `ThresholdedIQIntegration`, `Trace`, and the rest of its libraries.

## What the caller supplies

Both are the files a qblox-scheduler set-up has, read as JSON or YAML, so an existing set-up needs no
conversion.

- **Device configuration**: the quantum device, its elements and its edges. Per element, the ports, the clock
  frequencies, and the parameters of each gate (for a transmon: `rxy`, `measure`, `reset`). It says how a
  gate-level operation becomes pulses.
  A number that sets what is played has no default: a gate that needs one that is not set is refused.
- **Hardware configuration**: `hardware_description` (the cluster and the module in each slot),
  `hardware_options` (per port and clock: modulation frequencies, mixer corrections, gains, attenuations,
  latency corrections) and `connectivity` (which module output or input is which port).

Both are plain data handed to the function that needs them. qrace-control never fetches them, and never reads a file
the caller did not name.

## Instruments

- **Qblox cluster.** SCPI text over TCP port 5025. The instrument assembles Q1ASM itself, so qrace-control sends the
  program as text. Its limits (time grid, longest wait, waveform memory, sequencers per module) are constants
  named once in the Qblox crate.
- **Qblox SPI rack.** Serial bytes to the controller module. It holds static settings, the bias currents (S4g) and
  voltages (D5a). The caller sets and reads them through their own functions; they are not part of a schedule,
  and qblox-scheduler has no configuration for them to follow. A value is read from the rack each time, never
  remembered, and a ramp blocks until it is done. The serial port is opened with `serial2`.

**A range of cluster firmware is supported**, the one `qblox-instruments` states for its releases from 1.1.0
up: 0.13.0 up to, not including, 3.0.0. qrace-control sends only commands the lowest version has, and refuses an
instrument outside the range.

## Crates

One Cargo workspace. The folders of `crates/` say what each crate is for, and a crate depends only on those
listed above it:

| Folder | Crate | Does | Knows nothing of |
|---|---|---|---|
| `libs/dataset` | `qrace-control-dataset` | Measured values over named axes, in files that numpy reads | Everything else |
| `libs/error` | `qrace-control-error` | The error type every crate returns | Everything else |
| `libs/gates` | `qrace-control-gates` | The matrices of gates on one and two qubits, and the gates a matrix is taken apart into | Everything else |
| `libs/timeouts` | `qrace-control-timeouts` | The timeouts of a connection, which hold though signals interrupt a wait | Everything else |
| `compiler/qasm` | `qrace-control-qasm` | Lexer, hand-written parser, syntax tree | Schedules, instruments |
| `compiler/schedule` | `qrace-control-schedule` | Schedule, timed schedule, conversion from a syntax tree, compilation to device | Instruments |
| `instruments/qblox` | `qrace-control-qblox` | Compilation to Qblox instructions; the SCPI transport | Other instruments |
| `instruments/spirack` | `qrace-control-spirack` | The SPI rack's serial protocol | Schedules, other instruments |
| `interface/rust` | `qrace-control` | The public Rust API: the pipeline's functions | The C ABI |
| `interface/c` | `qrace-control-ffi` | The C ABI and its generated header | |
| `twin/emulator` | `qrace-control-emulator` | Emulated instruments for tests; not part of the library | Schedules, every crate above |
| `twin/twin` | `qrace-twin` | A chip and its wiring behind the emulated instruments | Schedules, every crate above the emulator |
| `twin/c` | `qrace-twin-ffi` | The twin's C ABI and its generated header | |
| `tools/bindgen` | `qrace-control-bindgen` | Reads the Rust source of a C ABI and writes `abi.json`, and from it the low layer of each wrapper in another language; not part of the library | Every crate above: it reads source, and links none |

- **`interface/`** is how a caller reaches the library: the Rust API and the C ABI. The wrappers in
  `bindings/` are the same for Python and Go.
- **`compiler/`** and **`instruments/`** are what the library does: the stages of the [pipeline](#pipeline) that
  know no instrument, then one crate for each instrument.
- **`libs/`** holds what every crate uses and none owns.
- **`twin/`** is the second thing built here: emulated instruments, a chip behind them, and its own C ABI.
- **`tools/`** holds what is run while developing and is in no library: the
  [wrapper generator](reference/bindgen.md).

The emulator and the twin know an instrument by its wire protocol only, as a real one does: they share no
code with the library they check, so a mistake in one is not repeated in the other. The library's crates use
them in tests only.

Inside `qrace-control-qblox`, compilation and transport are separate modules: compilation does no input or output,
and the transport knows nothing of schedules.

`qrace-control-qasm` is usable alone, by any project that only wants to parse OpenQASM 3.

## C ABI

- **Text, numbers and handles cross the boundary, not Rust's structs.** Source and documents go in as UTF-8
  text, read once into handles; the results of a run come out as arrays, and other measured values as
  JSON text. No language has to mirror a Rust
  struct's layout. The one `#[repr(C)]` struct is the twin's options, a few plain fields.
- **Stateful things are opaque handles**: a connection to an instrument is created, used and closed through
  functions.
- **Documents are opaque handles too**: a configuration, a schedule or instructions is read from text once,
  with its format given as a `QraceControlFormat`, and checked fully there; what compiles or runs takes the handles.
- **Every function returns a status code.** The message for the last error on the calling thread is read with a
  separate function.
- **qrace-control frees what qrace-control allocates.** Every buffer it returns has a matching free function.
- **No panic crosses the boundary.** A panic is caught and returned as an error.
- **`unsafe` is written in `qrace-control-ffi` only**, and generated into the addons for JavaScript, which call
  it. The Python wrapper has none of its own; PyO3 generates it.

The shape:

```c
QraceControlStatus qrace_control_qblox_connect(const char *address, uint32_t timeout_ms, QraceControlQbloxCluster **cluster);
QraceControlStatus qrace_control_qblox_upload_sequence(QraceControlQbloxCluster *cluster, uint32_t slot, uint32_t sequencer,
                                    const char *sequence_json);
QraceControlStatus qrace_control_hardware_config_read(const char *text, QraceControlFormat format, QraceControlHardwareConfig **config);
QraceControlStatus qrace_control_compile_to_device(const QraceControlSchedule *schedule, const QraceControlDeviceConfig *device,
                                QraceControlTimedSchedule **timed);
QraceControlStatus qrace_control_qblox_compile(const QraceControlTimedSchedule *timed, const QraceControlHardwareConfig *hardware,
                            QraceControlCompiledInstructions **compiled);
QraceControlStatus qrace_control_compiled_instructions_get_cluster(const QraceControlCompiledInstructions *compiled,
                                                const char *name, QraceControlClusterInstructions **instructions);
QraceControlStatus qrace_control_qblox_prepare(QraceControlQbloxCluster *cluster, const QraceControlClusterInstructions *instructions);
QraceControlStatus qrace_control_compile(const char *qasm, const QraceControlDeviceConfig *device, const QraceControlHardwareConfig *hardware,
                      uint32_t repetitions, const QraceControlConversionOptions *options,
                      QraceControlCompiledInstructions **compiled);
const char *qrace_control_last_error_message(void);
void qrace_control_free_string(char *text);
void qrace_control_qblox_close(QraceControlQbloxCluster *cluster);
```

## Wrappers

- **Python** binds the Rust API directly with PyO3, in `bindings/python`.
- **Go** binds the C ABI with cgo, in `bindings/go`.
- **Other languages** bind the C ABI through a low layer that is generated, under a layer written by hand in
  the language's own idiom. C++, C#, Dart, Java, Ruby, Swift, R, and JavaScript with TypeScript have both. The
  [wrapper generator](reference/bindgen.md) reads the source of a C ABI and writes what it is to `abi.json`,
  beside the crate's `Cargo.toml`: its functions, handles, structs and enums, and who frees what. From that it
  writes each language's low layer to `bindings/<language>/generated`: so far C++, in `bindings/cpp`, C#, in
  `bindings/csharp`, Dart, in `bindings/dart`, Java, in `bindings/java`, Ruby, in `bindings/ruby`, Swift, in
  `bindings/swift`, R, in `bindings/r`, and JavaScript with TypeScript, in `bindings/javascript`, whose layer
  is an addon in Rust that links the C ABI. It writes those of Go and Python too, for other libraries. It serves any
  library whose C ABI keeps to the same conventions, which those of qrace and `qrace-tuner` are to be given
  to it for.

A wrapper adds its language's idioms (exceptions or error values, native arrays) and no behaviour.

## Behaviour as a library

- **Calls block**, and those that talk to an instrument take a timeout.
- **A connection is used by one thread at a time.** Compilation holds no state and can run on any number of
  threads.
- **Errors are one type**, carrying a kind and a message. An error in a program also carries its line and
  column, which it shows before the message.
- **qrace-control never takes over its host**: it does not exit the process, print, install signal handlers, or keep
  global state.

## Testing

- **Emulators speak the real wire protocols**: a cluster over a socket, an SPI rack over a serial port, which is
  a pseudo-terminal and so needs Unix. The vendors' own dummies run inside Python, so a native library cannot
  connect to them.
- **The SPI rack emulator is driven by the vendor's driver too**: `spirack` under `qblox-instruments` sets and
  reads it, and the bytes they sent are a fixture that qrace-control's own are compared with.
- **The transport is checked against the vendor's dummy too**: `tests/reference/` puts the dummy cluster of
  `qblox-instruments` behind a socket, and the same cluster tests run against it.
- **Each stage is compared with its Python reference** on the same input: syntax trees with `openqasm3` and
  `openpulse`, timed schedules and compiled instructions with `qblox-scheduler`. Python is needed for these tests
  only.
- **Real hardware** is the last check before a release.

## The twin

The emulated cluster plays what it is given, on what it measures, and an input hears what a cable brings
back to it. The twin puts a
chip behind it, so that what a program measures is what the physics gives. It is for tests, of qrace-control and of
what is built on it, and is not part of the library. Its transmons, resonators and couplers are in;
the rest is in [the roadmap](../../../ROADMAP.md). How to use it is in [the reference](reference/twin.md).

It is two layers.

**The emulated cluster plays programs**, in `qrace-control-emulator`. This is what the instrument does, whatever
is wired to it:

- It assembles an uploaded Q1 program as a cluster does, and refuses what a cluster refuses.
- When sequencers are started, every started sequencer of every module runs from one common start, each to a
  timeline: what it played, set and acquired, and when.
- It makes each output from its timeline: waveforms, gains, offsets, the NCO, the mixer and the local
  oscillator.
- It acquires what arrives at each input: delayed, demodulated, integrated or weighted, thresholded and
  binned, or recorded by the scope. A result goes to the sequencers that play on it.

**The chip and its wiring**, in `qrace-twin`: the true parameters of the transmons, resonators and
couplers, and which output drives which line. It takes what the outputs play and the currents of the emulated
SPI rack, and gives what comes back to each input.

What joins the two is one trait of the emulator: given what every output played in a run, what arrives at each
input. The emulator has two of its own: nothing, where an input hears silence, and a cable from an output to
an input. The twin is the third.

- **Time is not real.** A run is played when it is started, and is done when it is played. Nothing waits a
  repetition time.
- **Signals are pulses on a carrier, each with its time**, not a stream of samples. One is sampled only
  where an acquisition integrates it or a chip needs it.
- **Each shot is played until the shots settle**, and a stretch between readings that repeats is worked out
  once, as tergite-twin does. A stretch played on populations within 1e-10 of those it was last played on
  leaves what it left then. Folding shots whose phases differ is [for later](../../../ROADMAP.md#the-control-library-and-the-twin).
- **Noise comes from a seed** the caller gives, so a test measures the same each time.
- **The wiring is written apart from the hardware configuration**, which the twin never reads: a mistake in
  the hardware configuration then shows, as a tone on the wrong line.
- **A transmon turns the way its `phase_direction` says.** tergite-twin found that Qblox documents one sign
  for a phase offset and a chip may show the other, by where the local oscillator sits. The emulator keeps an
  offset apart from the phase its NCO accumulates, and the chip adds or subtracts it.

The chip is tergite-twin's, ported by hand:

- **A transmon** has three levels, in a frame turning at its frequency. Drives turn it, and the time between
  them relaxes and dephases it (Lindblad). It is never reset: too short a repetition leaves it excited.
- **A resonator** is a hanger on a feedline. Its dip moves with its transmon's level. A reading draws the
  level from the populations and clears the coherences.
- **A coupler** is a transmon tuned by flux, from the current of an SPI rack and the pulses of a flux line. One
  whose line plays joins its two transmons into one cell; a parked one shifts their frequencies.

Its files are tergite-twin's models, read as TOML, JSON or YAML: the chip (`transmons`, `resonators`,
`couplers`) and the wiring (`drives`, `feedlines`, `fluxes`, `biases`).

The twin is a `Link`: it is asked what reaches an input over a stretch. An acquisition on a feedline's input
is a reading, and the emulator asks for them the earliest first across the cluster, so the chip is played
forward from one reading to the next. Its linear algebra is nalgebra's. Idling is exact, by the
exponential of the superoperator split by how many excitations an element of the density matrix
moves, which idling keeps. Pulses that overlap and flux pulses are played in short unitary steps, the
loss applied each nanosecond; a superoperator of the size of a coupled pair's, up to 441 by 441, would
take too long to exponentiate for each sample of a pulse. What a stretch between two readings does to
each dressed state is kept once the stretch repeats, as tergite-twin keeps it. A feedline's noise is
given to the emulator as a level, which draws it once for each integrated value rather than for each
sample.

Most of a shot's time goes to what each nanosecond of it plays, so the emulator builds a tone only
where an output plays and turns carriers by a step each sample. A drive or flux line's NCO is not
reset between shots, and its local oscillator runs on, so the phases of pulses on two lines differ
from shot to shot; a stretch that a pulse on a coupled pair depends on is then played each shot. A
flux pulse's carrier phase, and the phases of two drives that overlap, then differ each time they play,
but each of their samples does the same as a function of one phase: the carrier's, or the second
drive's against the first's, the first's a turn of the frame, which keeps the number of excitations.
Once a sample repeats, its unitary is kept as a Fourier sum over that phase, known within 1e-10 of
stepping through it, and a flat CZ is summed rather than stepped.
A chip can round a flux pulse's carrier phase to bins (`flux_phase_bins`, as tergite-twin does at 64), and
then the pulse at a bin is played as one superoperator of the cell, its loss applied around each 20 ns of
it, which is kept for every shot whose phase falls in the bin. That costs about 1e-3 in populations
over a CZ benchmark, of which the bin's width is most; a drive's phase is never rounded, as 20 rounds of
a drive's phase at 64 bins are off by 2e-2.
`cargo bench -p qrace-twin` measures a recalibration of a coupled pair.

It is started four ways, each giving the addresses of its clusters and racks, which a program then connects
to as to real ones:

- in Rust, by a function of `qrace-twin`;
- from a shell, by the `qrace-twin` binary;
- from Python, by `qrace.twin`, which calls the Rust crate as the rest of the wrapper does;
- from any other language, by the C ABI of `qrace-twin-ffi`, which follows [the rules](#c-abi) of
  `qrace-control-ffi`. It is a library of its own, so `qrace-control-ffi` carries no physics, and a shared one
  with names of its own, so that a program links it beside the static `qrace-control-ffi`.

It is checked three ways:

- **The assembler** against the one `qblox-instruments` ships: both take or refuse the same programs.
- **The played cluster** by what a cable gives, which is known in closed form: a square pulse at full scale
  is 1 in the IQ plane.
- **The chip** against tergite-twin, on the same chip and the same programs, and by measuring back the
  parameters it was given.

None of these is real hardware: the twin is written from the same sources as qrace-control, so the two can share
a misreading.

## qrace-tuner

A component of its own: a Rust library with a C ABI that tunes up a chip. Its calibration nodes are OpenQASM 3
programs with OpenPulse calibrations, run through qrace-control, and its analysis is in Rust. Its design and its
roadmap are in its folder.

- **It depends on qrace-control, never the reverse.** Nothing here names it in code.
- **It uses the public API only**: what any caller of the `qrace-control` crate has. A thing it needs is added
  here as a feature for every caller, with its tests and documentation, and never as a back door.
- **It is tested on the twin**, which it depends on for tests only.
- **Its tests run with each change here** that can break it.

## What it is built from

qrace-control is Apache-2.0.

- **`openqasm3` and `openpulse`** (Apache-2.0): the reference parser, ported to Rust by hand. ANTLR, which
  generates the reference, has no official Rust target. Qiskit's Rust `openqasm3_parser` is not used: one
  benchmark found it parsing few of its test files, and its `defcal` support is unconfirmed.
- **`qblox-scheduler`** (BSD-3-Clause): the schedule, its names, both configuration files, and how a schedule
  becomes Q1ASM. It takes no OpenQASM 3; an OpenQASM 2 adapter is in its unreleased changes. quantify-scheduler is
  deprecated and is not a reference.
- **`qblox-applications`**: the transmon element, which says how a transmon's gates become pulses. It moved out
  of qblox-scheduler at 1.0.0 and is not published, so no code is derived from it: qrace-control reads the element's
  fields from qblox-scheduler's shipped example and makes its gates as quantify-scheduler's transmon did, with
  qblox-scheduler's pulse and measurement factories.
- **`qblox-instruments`** (BSD 4-Clause) and **`spirack`** (MIT): the commands and bytes each operation sends.
- **`tergite-twin`** (Apache-2.0): the twin's chip, its wiring, and how a sequencer's program becomes a
  timeline, an output and an acquisition. It runs inside the Python driver of `qblox-instruments`, so it is
  ported, not called.

Code derived from any of them keeps its notices. BSD 4-Clause carries an advertising clause, so the Qblox
transport is written from the protocol the driver speaks, not translated from the driver's code.

## Risks

- **Size**: the compiler is most of the work. The Qblox part of the deprecated quantify-scheduler alone was about
  11,000 lines of Python.
- **Firmware tracking**: a Qblox firmware release may change commands or Q1ASM, and qrace-control must follow.
- **Drift from `qblox-scheduler`**: Qblox keeps improving its compiler, and its documentation calls it a public
  beta, so names and file formats may still move. The comparison tests show where qrace-control falls behind.
- **A twin that agrees with a wrong library**: the twin and the library are written from the same reading of
  Qblox's documentation and source. Comparing with tergite-twin and with the vendor's assembler narrows this;
  only hardware closes it.
- **The assembler**: tergite-twin uses the one `qblox-instruments` ships. The twin here has its own, and its
  limits and messages must be the cluster's.
