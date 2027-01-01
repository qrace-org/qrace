# Python

The Python package compiles OpenQASM 3 programs and schedules for a Qblox cluster and runs them, runs sequences written by
hand, sets SPI racks and starts [the twin](./twin.md). It needs no `qblox-instruments`. This runs a sequence on one
sequencer:

```python
from qrace.control import ControlError
from qrace.control.qblox import Cluster, Sequence, Waveform

sequence = Sequence(
    program="play 0, 0, 100\nstop",
    waveforms={"block": Waveform(data=(0.5,) * 100, index=0)},
)

try:
    with Cluster.connect("192.168.0.2", timeout=10.0) as cluster:
        cluster.upload_sequence(2, 0, sequence)  # slot 2, sequencer 0
        cluster.arm_sequencer(2, 0)
        cluster.start_sequencer(2, 0)
        status = cluster.wait_for_sequencer(2, 0, timeout=10.0)
        print(status.state)  # a SequencerState, such as SequencerState.STOPPED
except ControlError as error:
    print(error.kind, error)  # an ErrorKind, such as ErrorKind.TIMEOUT
```

## Install

```sh
pip install "qrace[control]"
```

It needs Python 3.10 or later, on Linux (x86_64 or arm64) with glibc 2.34 or later, or on macOS 13 or later
on Apple silicon.

To build it from a checkout takes a Rust toolchain and
[uv](https://docs.astral.sh/uv/):

```sh
cd bindings/python
uv sync            # builds the extension module into .venv
uv run python examples/run_sequence.py <address> <slot> <sequencer> <sequence file>
```

## The API

`Cluster` has the methods of the [Rust API](./qblox-cluster.md#the-api), under the same names,
but for `calibrate_lo` and `calibrate_sidebands`, which are of Rust alone: `prepare` calibrates the
mixers that the [hardware configuration](./qblox-compiler.md#automatic-mixer-calibration) asks for.
Timeouts are seconds, as floats, and default to 10.

| Python | Returns |
| --- | --- |
| `Cluster.connect(address, timeout=10.0)` | A `Cluster`; also a context manager that closes itself. |
| `close()` | Nothing. Closing twice does nothing. |
| `get_identity()` | An `Identity`: `manufacturer`, `model`, `serial`, `firmware_version`, `scpi_version` (a `ScpiVersion`). |
| `get_modules()` | A mapping from slot, an `int`, to a `Module`: `slot`, `model`, `is_rf`. |
| `upload_sequence(slot, sequencer, sequence)` | Nothing. `sequence` is a `Sequence`: `program`, and `waveforms`, `weights` (each a `Waveform` of `data` and `index`) and `acquisitions` (each an `AcquisitionSpec` of `num_bins` and `index`) by name. `Sequence.from_json` and `Sequence.from_file` read a sequence file. |
| `arm_sequencer`, `start_sequencer`, `stop_sequencer` | Nothing. |
| `start_all_sequencers()`, `stop_all_sequencers()` | Nothing. Start every armed sequencer together; stop every sequencer. |
| `delete_acquisition_data(slot, sequencer)` | Nothing. Clears what a sequencer acquired, keeping its acquisitions. |
| `store_scope_acquisition(slot, sequencer, name)` | Nothing. Moves the trace the module's scope recorded into an acquisition. |
| `get_sequencer_status(slot, sequencer)` | A `SequencerStatus`: `status` (a `SequencerStatuses`), `state` (a `SequencerState`), `exit_code`, `info_flags`, `warn_flags`, `err_flags`, `log`. |
| `wait_for_sequencer(slot, sequencer, timeout=10.0)` | The status once the sequencer is no longer running. |
| `get_acquisitions(slot, sequencer)` | A mapping by acquisition name to an `Acquisition`: `index`, and `acquisition.scope` and `acquisition.bins` (`integration.path0`, `integration.path1`, `threshold`, `avg_cnt`), as `qblox-instruments` returns them. Empty bins are NaN. |
| `check_error_queue()` | Nothing; raises if the queue held anything. |
| `set_reference_source(is_internal)` | Nothing. |
| `set_module_parameter(slot, parameter, index, value)`, `get_module_parameter(slot, parameter, index)` | Nothing, and a `float`. `parameter` is a `qrace.control.qblox.ModuleParameter`: `OUTPUT_ATTENUATION`, `INPUT_ATTENUATION`, `INPUT_GAIN`, `DAC_OFFSET`, `OUTPUT_AMPLIFIER_OFFSET`, `INPUT_OFFSET`, `LO_FREQUENCY` or `LO_ENABLED`. |
| `get_sequencer_config(slot, sequencer)`, `get_scope_config(slot)` | A dict, as the cluster keeps it: the instrument's own JSON, and the one place a dict stays, as its settings are open-ended. |
| `update_sequencer_config(slot, sequencer, changes)`, `update_scope_config(slot, changes)` | Nothing. `changes` is a dict from JSON pointer to value: `{"/awg/0/nco/freq_hz": 50e6}`. |
| `get_io_channel_config(slot, channel)`, `update_io_channel_config(slot, channel, changes)` | The configuration of a channel of a [QTM](./qblox-compiler.md#the-qtm), a dict; `changes` is a dict from the name of a value to what to set it to: `{"out_mode": "high"}`. |
| `get_io_channel_scope_data(slot, channel)` | A list: what the scope of a channel of a QTM recorded since it was last read. |
| `get_channel_map(slot, sequencer)`, `get_acquisition_channel_map(slot, sequencer)` | A tuple of two tuples: the channels of path 0 and of path 1. |
| `set_channel_map(slot, sequencer, channel_map)`, `set_acquisition_channel_map(slot, sequencer, channel_map)` | Nothing. `channel_map` is two sequences of whole numbers, `([0], [1])`. |
| `prepare(instructions)`, `start(instructions)` | Nothing. `instructions` is a `ClusterInstructions`: one cluster's entry of what `compile` returned. |
| `wait_done(instructions, timeout=10.0)` | Nothing; raises if a sequencer is still running, or stopped on an error. |
| `stop_run()` | Nothing. Stops the run from another thread: see [Stopping a run](./qblox-compiler.md#stopping-a-run). |
| `get_results(instructions)` | A mapping by acquisition label to an `AcquisitionResult`: `protocol` (an `AcquisitionProtocol`), `bin_mode` (a `BinMode`), `repetitions` and `values`: a tuple of `complex`, of `float` for a thresholded acquisition, a count of triggers or a `Timetag` (nanoseconds), of tuples of `float` for a `TimetagTrace`, or a `Distribution` of `counts` and `occurrences` for a distribution of counts. See [Results](./qblox-compiler.md#results). |

## Types

What a cluster answers and is given, a chip and its wiring, and a ramp are qrace-control's own Rust
types, as frozen classes made by keyword, `Waveform(data=[0.5] * 4, index=0)`, with an attribute for
each field. Each is checked by Rust where it is made, so none that is wrong exists:

- A value of the wrong Python type, or a keyword the class does not have, raises `TypeError`.
- A value Rust refuses, such as a sample outside -1 to 1, a negative index or a NaN gain, raises
  `ControlError` of the kind `ErrorKind.INVALID_INPUT`.

`to_dict()` gives the plain values of one, with an enum as its value, and `from_dict(data)` reads
them back; anything wrong in what it reads, a type included, is a `ControlError` of the kind
`ErrorKind.INVALID_INPUT`. `replace(**changes)` is a copy with some fields changed, checked again.
Two are equal if their fields are, NaN equal to NaN, and hash alike if they are equal; they pickle
and copy.

The enums, such as `SequencerState`, `ModuleParameter` and `Span`, are `enum.Enum` classes made from
the Rust ones. A field or an argument takes a member, not its name; `from_dict` takes its value.

A failing call raises `ControlError`, with a `kind`, the `line` and `column` of a program it is
at, the `reason` without either, and, for many refusals of a program, a
[`detail`](./errors.md) that says what it is about.

## Configurations, schedules and instructions

A hardware configuration, a device configuration, a schedule and instructions are types of their own,
not dicts or text: `qrace.control.qblox.HardwareConfig`, `control.DeviceConfig`, `control.Schedule`,
`qrace.control.qblox.TimedSchedule`, `qrace.control.qblox.ClusterInstructions` and
`qrace.control.qblox.CompiledInstructions`. Each is made by `from_dict(data)`, `from_json(text)` or
`from_file(path)` (and `from_yaml(text)` for the two configurations; a file is read by its
extension, `.json`, `.yaml` or `.yml`), and is read once, there: an attribute it does not have, one
of the wrong type or one out of its range raises `ControlError` of the kind
`ErrorKind.INVALID_INPUT`, so none that is wrong exists to be compiled. It cannot change; `to_dict()`
gives its plain values and `to_json()` its JSON, for what a caller wants to inspect or to edit and
read again. A function that takes one has nothing left to check, and a string or a dict where one is
wanted is a `TypeError`. They are the formats of qblox-scheduler, which has hundreds of attributes, so
they hold what they read as a whole and do not have a class for each attribute, as the
[twin](./twin.md)'s chip has. They are equal if what they write is, hash alike, and pickle.

What a caller needs of them are attributes:

| Type | Has |
| --- | --- |
| `DeviceConfig` | `name`, `scheduling_strategy` (a `SchedulingStrategy`), `elements` (the names of its qubits). `DeviceConfig(name="chip")` is one of no qubits, for a schedule of pulses alone. |
| `Schedule` | `name`, `repetitions`, `acquisitions` (label to bit or `None`, for a device that numbers them), and `with_repetitions(n)`: a copy run `n` times. |
| `TimedSchedule` | `name`, `repetitions`, `clocks`, `duration` (seconds until its last operation ends), `operations` (each a `TimedOperation` with `time`, `duration` and `operation`, the typed operation of `qrace.control.operations`), `leaf_operations` (those inside inner schedules and loops too, a loop's first pass only) and `with_repetitions(n)`. |
| `CompiledInstructions` | `clusters`, each cluster's `ClusterInstructions` by name, the same objects on each access, and `generic`. |
| `ClusterInstructions` | `repetitions`. |

## Build a schedule

A schedule is built in code with `control.ScheduleBuilder` and the operation classes of
`qrace.control.operations`, which are qblox-scheduler's: the gates (`X`, `Rxy`, `CZ`, `Measure`,
`Reset`, ...), the pulse-level operations (`SquarePulse`, `DRAGPulse`, `NumericalPulse`,
`SetClockFrequency`, `ThresholdedIQIntegration`, `Timetag`, ...), `LoopOperation` and
`ConditionalOperation`. Each is a frozen class made by keyword, as the records are, and Rust checks
it when it is made: a field it does not have or one of the wrong type is a `TypeError`, a value it
cannot have, such as a negative duration or an empty port, `ErrorKind.INVALID_INPUT`. The fields and
their units are qblox-scheduler's: seconds, degrees, hertz, and amplitudes as fractions of full scale;
a clock that can be left out is `cl0.baseband`, or `digital` on a digital port.

```python
from qrace.control import ReferencePoint, ScheduleBuilder, TimingConstraint
from qrace.control.operations import H, LoopOperation, Measure, Reset, SquarePulse, X

builder = ScheduleBuilder(name="ramsey", repetitions=1024, clocks={"q0.01": 5.1e9})
builder.add(Reset(qubits=("q0",)))
builder.add(H(qubits=("q0",)), label="h")
builder.add(SquarePulse(amplitude=0.25, duration=20e-9, port="q0:mw"),
            rel_time=40e-9, ref_op="h", ref_pt=ReferencePoint.END)
builder.add(LoopOperation(body=X(qubit="q0"), repetitions=4))
builder.add(Measure(qubits=("q0",), acq_label="m0"),
            timing_constraints=(TimingConstraint(rel_time=1e-6),))
schedule = builder.build()  # a control.Schedule
```

`add(operation, *, label, rel_time, ref_op, ref_pt, ref_pt_new, timing_constraints)` places an
operation, by default where the one before it ends; a label another operation has is refused there.
An operation may also be a `Schedule`, done as one, and the body of a loop or a conditional operation
is any operation. `build()` checks the schedule, such as that each label an operation is placed
against is one an operation has, and returns a `Schedule`; the builder can be added to and built
again. A schedule read with `Schedule.from_dict` is checked as fully: each of its operations as
these classes are.

## Run a program

`control.compile(program, device_config, hardware_config, repetitions=1)` compiles an
[OpenQASM 3](./openqasm.md) program (text, as it is written) for the clusters of a hardware
configuration, with a `DeviceConfig` and a `HardwareConfig`.

```python
from pathlib import Path

from qrace import control
from qrace.control import DeviceConfig
from qrace.control.qblox import Cluster, HardwareConfig

compiled = control.compile(
    Path("program.qasm").read_text(),
    DeviceConfig.from_file("device.yaml"),
    HardwareConfig.from_file("hardware.yaml"),
    repetitions=1024,
)
instructions = compiled.clusters["cluster0"]  # by cluster name

with Cluster.connect("192.168.0.2") as cluster:
    cluster.prepare(instructions)
    cluster.start(instructions)
    cluster.wait_done(instructions)
    results = cluster.get_results(instructions)
bits = results["c"].values  # 0.0 or 1.0 for every repetition
```

For a register, `bit[2] c;`, the results are `c[0]` and `c[1]`, and
`qrace.control.qblox.join_bits(results, "c")` is a list of one `int` for each repetition, with `c[0]` as
its lowest bit: see [the bits of a register](./qblox-compiler.md#the-bits-of-a-register).

`control.compute_outputs(program, results, 1024)` is a dict by name of an `OutputResult` for each
[`output`](./openqasm.md#outputs) of the program: `kind` (an `OutputType`), `width`, `shape` and
`values`, a tuple of `bool`, `int` or `float`, repetition by repetition. It takes `inputs`,
`includes` and `time_step` as `compile` does.

The values of the program's [inputs](./openqasm.md#inputs) and the text of the
[files it includes](./openqasm.md#included-files) are keyword arguments of `compile` and of
`convert_to_schedule`:

```python
compiled = control.compile(
    program, device, hardware, 1024,
    inputs={"theta": 0.5, "count": 3},
    includes={"mygates.inc": Path("mygates.inc").read_text()},
)
```

An input that is an array is given a list, with a list in it for each dimension after the first:
`inputs={"places": [3, 1, 2]}`.

`control.inspect_program(program, includes=...)` reads what a program declares, without
converting it: `qubit_registers` and `bit_registers` (each a `name`, a `size` and whether it
`is_global`, in the order declared), the `highest_hardware_qubit` `$i` named anywhere, the
`calibrations` (the `name`, `qubits`, `argument_count` and `has_result` of each `defcal`) and the
`externs` (`name`, `argument_count`), those of included files among them, and the `frames`
that `cal`s and `defcal`s name, whether or not anything has them. It only parses, so a
register of any size is reported, and it is cheap enough to check every program that is
uploaded. In Rust it is `qrace_control::schedule::inspect_program`, in Go
`qasm.Inspect` and in C `qrace_control_qasm_inspect`.

`max_operations`, another keyword argument of both, is the most operations the schedule may
have, those inside loops counted once: a program that needs more is `UNSUPPORTED` while it is
converted. Without it there is no limit, and a loop that is written out, as every loop is under
numbered acquisitions, can ask for millions of operations. Go has it as `Options.MaxOperations`,
and C as `qrace_control_conversion_options_set_max_operations`.

`time_step`, another keyword argument of both, is how long [`1dt`](./openqasm.md#the-unit-dt) is, in
seconds: `control.compile(program, device, hardware, time_step=1e-9)`. It is a number: `True` is a
`TypeError`.

`control.convert_to_schedule(program, repetitions=1024)` returns the [`Schedule`](./schedule.md)
the program is, run once if `repetitions` is not given; `schedule.with_repetitions(n)` is a copy run
`n` times. `examples/run_program.py` runs a program file and counts what each bit measured, and
`examples/run_two_qubits.py` first sets the flux biases on an SPI rack.

## Set an SPI rack

`qrace.control.spirack.SpiRack` sets and reads the currents and voltages of a
[Qblox SPI rack](./spi-rack.md).

```python
from qrace.control.spirack import Ramp, SpiModuleType, SpiRack

with SpiRack.connect("/dev/ttyACM0", timeout=1.0) as rack:
    rack.add_spi_module(2, SpiModuleType.S4G)          # the module at address 2 is an S4g
    rack.set_current(2, 0, 1.5e-3)           # module 2, dac 0, in amperes
    print(rack.get_current(2, 0), rack.get_span(2, 0))

    rack.set_ramp(2, 0, Ramp(rate=1e-3, max_step=0.5e-3))
    rack.set_current(2, 0, 0.0)              # returns when the ramp is done
```

Its methods are those of the Rust `SpiRack`, with a module type as a `SpiModuleType` (`S4G` or
`D5A`), a span as a `Span` (`RANGE_MAX_BI`, `RANGE_2V_BI` and so on) and a ramp as a `Ramp`; a name or a
dict where one of them is wanted is a `TypeError`. `get_battery_voltages` returns a tuple,
`get_modules` a dict from address to `SpiModuleType`, and `get_ramp` a `Ramp`, or `None`; `clear_ramp` takes a ramp off. A call that
waits, a ramp among them, does not hold the interpreter, but other calls on the same rack wait for
it. `connect` takes the serial port of the rack, or the `socket://host:port` of an
[emulated one](./spi-rack.md#the-emulator). `examples/set_spi_rack.py` sets one DAC and reads it back.

A ramp is [stopped](./spi-rack.md#stopping-a-ramp) by `rack.stop_ramp()` from another thread, and
the call that ramps then raises an error of the kind `ErrorKind.STOPPED`; `rack.is_ramping()` says whether
one is under way. Ctrl-C stops a ramp too, and `KeyboardInterrupt` is raised from the call. Either
way the DAC stays at the step it is on:

- Ctrl-C reaches the main thread, as every signal of Python does. It stops the ramp when the main
  thread is in a call on the rack: the one that ramps, or one that waits for a ramp that another
  thread asked for, `close` among them. A ramp of another thread runs on while the main thread is
  elsewhere, such as in `thread.join()`: catch `KeyboardInterrupt` there and call `stop_ramp`.
- A handler of `SIGINT` that does not raise leaves the ramp running.

```python
try:
    rack.set_current(2, 0, 10e-3)
except KeyboardInterrupt:
    print("stopped at", rack.get_current(2, 0))
    raise
```

## Start a twin

`qrace.twin.Twin` starts a [digital twin](./twin.md) of the instruments, the wiring and the chip, for tests:

```python
from qrace.control.qblox import Cluster
from qrace.twin import Chip, Twin, Wiring

chip = Chip.from_file("chip.toml")
wiring = Wiring.from_file("wiring.toml")
with Twin.start(chip, wiring, seed=7) as twin:
    with Cluster.connect(twin.cluster_address, 5.0) as cluster:
        ...
    print(twin.rack_addresses)  # {"spi": "socket://127.0.0.1:..."}
```

A chip and a wiring are [types](#types) of the twin's Rust ones: `Chip`, `Transmon`, `Resonator`,
`Coupler`, `Wiring`, `Connector`, `Feedline`, `FluxLine` and `BiasLine`, made with the attributes the
[twin](./twin.md) reads, so a chip can be written in Python as well as read from a file, and no chip
with a misspelled name or a t2 above twice its t1 exists to be started:

```python
from qrace.twin import Chip, Resonator, Transmon

transmon = Transmon(frequency=4.8e9, anharmonicity=-230e6, rabi_frequency=25e6, t1=60e-6, t2=50e-6)
resonator = Resonator(frequency=6.5e9, dispersive_shift=-1e6, bare_frequency=6.502e9,
                      critical_amplitude=0.5, internal_quality=1e6, coupling_quality=2e4)
chip = Chip(transmons={"q0": transmon}, resonators={"q0": resonator}, flux_phase_bins=64)
```

`Chip.from_toml`, `from_json`, `from_yaml` and `from_file` (by its extension, `.toml`, `.json`,
`.yaml` or `.yml`), and `Wiring`'s, check as they read. `PhaseDirection` and `ModuleType` are enums.

`Twin.start` takes the keywords `cluster`, `port`, `seed`, `modules` (a `ModuleType` by slot) and
`idn`. A chip and a wiring that do not fit, or an option that is refused, raise `ControlError` of
the kind `ErrorKind.INVALID_INPUT`, and an instrument that cannot listen, as on a port in use, of the kind
`ErrorKind.CONNECTION`. The twin stops at the end of the `with`, at `stop()`, or once nothing refers to it.
`other_clusters` names the further clusters of [a twin of several](./twin.md#several-clusters), each an
`OtherCluster`, whose addresses are `other_cluster_addresses`.

## Compile a schedule

`qrace.control.qblox.compile(schedule, hardware_config)` compiles a
[timed schedule](./timed-schedule.md) for the clusters of a
[hardware configuration](./qblox-compiler.md#hardware-configuration), a `TimedSchedule` and a
`HardwareConfig`. The result is a `CompiledInstructions`: `clusters`, each cluster's
`ClusterInstructions` by name, and `generic`, the settings of
[external local oscillators](./qblox-compiler.md#external-local-oscillators), empty if there are none.

```python
from pathlib import Path

from qrace.control.qblox import Cluster, HardwareConfig, TimedSchedule, compile

compiled = compile(TimedSchedule.from_file("schedule.json"), HardwareConfig.from_file("hardware.yaml"))
instructions = compiled.clusters["cluster0"]  # by cluster name

with Cluster.connect("192.168.0.2") as cluster:
    cluster.prepare(instructions)  # settings, programs, waveforms
    cluster.start(instructions)  # all sequencers together
    cluster.wait_done(instructions)
    for label, result in cluster.get_results(instructions).items():
        print(label, result.values)
```

`compile` returns [the instructions](./qblox-compiler.md#compiled-instructions) as types:
`instructions.to_dict()` gives them as dicts, with slots and sequencer indices as `int` keys, which
survive `json.dumps` and `json.loads`; `ClusterInstructions.from_json` and `from_dict` read them
again, and refuse what is not instructions.

`control.compile_to_device(schedule, device_config)` compiles a [schedule](./schedule.md) of gates
to a `TimedSchedule` with a [device configuration](./device-configuration.md): a `Schedule` and a
`DeviceConfig`. A device configuration read with `json.load` and made with `DeviceConfig.from_dict`
may have `nan` where a value is not set.

```python
from qrace.control import DeviceConfig, Schedule, compile_to_device

timed = compile_to_device(Schedule.from_file("gates.json"), DeviceConfig.from_file("device.yaml"))
compiled = compile(timed, HardwareConfig.from_file("hardware.yaml"))
```

`examples/run_schedule.py` compiles and runs a schedule file and prints what it measured. With a
device configuration as its last argument, the schedule is one of gates.

A sequence with an acquisition, and what `get_acquisitions` returns for it:

```python
sequence = Sequence(
    program="move 0, R0\nacquire 0, R0, 100\nstop",
    acquisitions={"readout": AcquisitionSpec(num_bins=10, index=0)},
)
# ...
acquisitions = cluster.get_acquisitions(4, 0)
bins = acquisitions["readout"].acquisition.bins
bins.integration.path0  # ten floats
bins.avg_cnt            # ten ints
```

Every failing call raises `control.ControlError`. Its `kind` is a `control.ErrorKind`: `CONNECTION`,
`TIMEOUT`, `PROTOCOL`, `INSTRUMENT`, `UNSUPPORTED`, `INVALID_INPUT`, `STOPPED` or `INTERNAL`.
Its `line` and `column` are where in the text of a program the failure is, from 1, or `None`.
An argument of the wrong type raises `TypeError`, as in any Python call: so does a dict or text
where a `Schedule`, a configuration or instructions are wanted, and the name of a member where an
enum is. An argument out of its range, such as `repetitions=0`, raises `ControlError` of the kind
`INVALID_INPUT`. `Cluster()` raises `TypeError`: a cluster is made with `Cluster.connect`. An
`ControlError` pickles with its kind and place.

Calls release the interpreter lock while they wait for the cluster. Several threads may share a
`Cluster`; their calls run one at a time.
