# Design

rfqontrol turns an OpenQASM 3 program into the instructions a radio frequency (RF) controller runs, sends them,
and returns the results. It is a Rust library with a C ABI, so any language that can call C can use it, and no
Python runs at any point.

For Qblox hardware it replaces `qblox-scheduler`, `qblox-instruments` and `spirack` together. It keeps
qblox-scheduler's names and configuration files, so what is written for one works with the other.

This opens quantum control to languages other than Python. Libraries that work at the level of quantum
abstractions (Qiskit and the like) reach it through the OpenQASM 3 they already export, so none needs its own
adapter. Applications such as tergite-backend sit a level above and call it; rfqontrol knows nothing of them.

What is left to build, and in what order, is in [ROADMAP.md](./ROADMAP.md).

## Scope

The long-term aim is every common controller (Qblox clusters, Qblox SPI racks, IMP's Presto, ...). The first
version covers:

- **An OpenQASM 3 subset**: gates, `measure`, `reset`, `delay`, `barrier`, classical registers, shots, and `cal`
  and `defcal` blocks in OpenPulse.
- **Qblox clusters**, on firmware 0.13.0 up to, not including, 3.0.0.
- **Qblox SPI racks**: currents and voltages on S4g and D5a modules.

It leaves out:

- **Real-time control flow**: branching on a measurement within a shot.
- **Calibration itself.** rfqontrol reads a device configuration; producing one is the caller's work.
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

Both are plain data handed to the function that needs them. rfqontrol never fetches them, and never reads a file
the caller did not name.

## Instruments

- **Qblox cluster.** SCPI text over TCP port 5025. The instrument assembles Q1ASM itself, so rfqontrol sends the
  program as text. Its limits (time grid, longest wait, waveform memory, sequencers per module) are constants
  named once in the Qblox crate.
- **Qblox SPI rack.** Serial bytes to the controller module. It holds static settings, the bias currents (S4g) and
  voltages (D5a). The caller sets and reads them through their own functions; they are not part of a schedule,
  and qblox-scheduler has no configuration for them to follow. A value is read from the rack each time, never
  remembered, and a ramp blocks until it is done. The serial port is opened with `serial2`.

**A range of cluster firmware is supported**, the one `qblox-instruments` states for its releases from 1.1.0
up: 0.13.0 up to, not including, 3.0.0. rfqontrol sends only commands the lowest version has, and refuses an
instrument outside the range.

## Crates

One Cargo workspace. A crate depends only on those listed above it.

| Crate | Does | Knows nothing of |
|---|---|---|
| `rfqontrol-error` | The error type every crate returns | Everything else |
| `rfqontrol-qasm` | Lexer, hand-written parser, syntax tree | Schedules, instruments |
| `rfqontrol-schedule` | Schedule, timed schedule, conversion from a syntax tree, compilation to device | Instruments |
| `rfqontrol-qblox` | Compilation to Qblox instructions; the SCPI transport | Other instruments |
| `rfqontrol-spirack` | The SPI rack's serial protocol | Schedules, other instruments |
| `rfqontrol` | The public Rust API: the pipeline's functions | The C ABI |
| `rfqontrol-ffi` | The C ABI and its generated header | |
| `rfqontrol-emulator` | Emulated instruments for tests; not part of the library | Schedules |

Inside `rfqontrol-qblox`, compilation and transport are separate modules: compilation does no input or output,
and the transport knows nothing of schedules.

`rfqontrol-qasm` is usable alone, by any project that only wants to parse OpenQASM 3.

## C ABI

- **Text and numbers cross the boundary, not structs.** Source and both configurations go in as UTF-8 text;
  compiled instructions and measured values come out as JSON text. No language has to mirror a Rust struct's
  layout.
- **Stateful things are opaque handles**: a connection to an instrument is created, used and closed through
  functions.
- **Every function returns a status code.** The message for the last error on the calling thread is read with a
  separate function.
- **rfqontrol frees what rfqontrol allocates.** Every buffer it returns has a matching free function.
- **No panic crosses the boundary.** A panic is caught and returned as an error.
- **`unsafe` is written in `rfqontrol-ffi` only.** The Python wrapper has none of its own; PyO3 generates it.

The shape:

```c
RfqStatus rfq_qblox_connect(const char *address, uint32_t timeout_ms, RfqQbloxCluster **cluster);
RfqStatus rfq_qblox_upload_sequence(RfqQbloxCluster *cluster, uint32_t slot, uint32_t sequencer,
                                    const char *sequence_json);
RfqStatus rfq_compile_to_device(const char *schedule_json, const char *device_config, char **json);
RfqStatus rfq_qblox_compile(const char *schedule_json, const char *hardware_config, char **json);
RfqStatus rfq_qblox_prepare(RfqQbloxCluster *cluster, const char *instructions_json);
RfqStatus rfq_compile(const char *qasm, const char *device_config, const char *hardware_config,
                      uint32_t repetitions, char **json);
const char *rfq_last_error_message(void);
void rfq_free_string(char *text);
void rfq_qblox_close(RfqQbloxCluster *cluster);
```

## Wrappers

- **Python** binds the Rust API directly with PyO3, in `bindings/python`.
- **Go** binds the C ABI with cgo, in `bindings/go`.

A wrapper adds its language's idioms (exceptions or error values, native arrays) and no behaviour.

## Behaviour as a library

- **Calls block**, and those that talk to an instrument take a timeout.
- **A connection is used by one thread at a time.** Compilation holds no state and can run on any number of
  threads.
- **Errors are one type**, carrying a kind and a message. An error in a program also carries its line and
  column, which it shows before the message.
- **rfqontrol never takes over its host**: it does not exit the process, print, install signal handlers, or keep
  global state.

## Testing

- **Emulators speak the real wire protocols**: a cluster over a socket, an SPI rack over a serial port, which is
  a pseudo-terminal and so needs Unix. The vendors' own dummies run inside Python, so a native library cannot
  connect to them.
- **The SPI rack emulator is driven by the vendor's driver too**: `spirack` under `qblox-instruments` sets and
  reads it, and the bytes they sent are a fixture that rfqontrol's own are compared with.
- **The transport is checked against the vendor's dummy too**: `tests/reference/` puts the dummy cluster of
  `qblox-instruments` behind a socket, and the same cluster tests run against it.
- **Each stage is compared with its Python reference** on the same input: syntax trees with `openqasm3` and
  `openpulse`, timed schedules and compiled instructions with `qblox-scheduler`. Python is needed for these tests
  only.
- **Real hardware** is the last check before a release.

## What it is built from

rfqontrol is Apache-2.0.

- **`openqasm3` and `openpulse`** (Apache-2.0): the reference parser, ported to Rust by hand. ANTLR, which
  generates the reference, has no official Rust target. Qiskit's Rust `openqasm3_parser` is not used: one
  benchmark found it parsing few of its test files, and its `defcal` support is unconfirmed.
- **`qblox-scheduler`** (BSD-3-Clause): the schedule, its names, both configuration files, and how a schedule
  becomes Q1ASM. It takes no OpenQASM 3; an OpenQASM 2 adapter is in its unreleased changes. quantify-scheduler is
  deprecated and is not a reference.
- **`qblox-applications`**: the transmon element, which says how a transmon's gates become pulses. It moved out
  of qblox-scheduler at 1.0.0 and is not published, so no code is derived from it: rfqontrol reads the element's
  fields from qblox-scheduler's shipped example and makes its gates as quantify-scheduler's transmon did, with
  qblox-scheduler's pulse and measurement factories.
- **`qblox-instruments`** (BSD 4-Clause) and **`spirack`** (MIT): the commands and bytes each operation sends.

Code derived from any of them keeps its notices. BSD 4-Clause carries an advertising clause, so the Qblox
transport is written from the protocol the driver speaks, not translated from the driver's code.

## Risks

- **Size**: the compiler is most of the work. The Qblox part of the deprecated quantify-scheduler alone was about
  11,000 lines of Python.
- **Firmware tracking**: a Qblox firmware release may change commands or Q1ASM, and rfqontrol must follow.
- **Drift from `qblox-scheduler`**: Qblox keeps improving its compiler, and its documentation calls it a public
  beta, so names and file formats may still move. The comparison tests show where rfqontrol falls behind.
