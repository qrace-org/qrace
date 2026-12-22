# Python

The Python wrapper is in `bindings/python`. It binds the Rust API with PyO3 and needs no
`qblox-instruments`.

```python
from rfqontrol import RfqontrolError
from rfqontrol.qblox import Cluster

sequence = {
    "program": "play 0, 0, 100\nstop",
    "waveforms": {"block": {"data": [0.5] * 100, "index": 0}},
}

try:
    with Cluster.connect("192.168.0.2", timeout=10.0) as cluster:
        cluster.upload_sequence(2, 0, sequence)  # slot 2, sequencer 0
        cluster.arm_sequencer(2, 0)
        cluster.start_sequencer(2, 0)
        status = cluster.wait_for_sequencer(2, 0, timeout=10.0)
        print(status["state"])
except RfqontrolError as error:
    print(error.kind, error)  # an ErrorKind, such as ErrorKind.TIMEOUT
```

## Install

Until wheels are published, build it from a checkout. It needs a Rust toolchain and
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
| `get_identity()` | A dict: `manufacturer`, `model`, `serial`, `firmware_version`, `scpi_version`. |
| `get_modules()` | A dict from slot, an `int`, to `{"slot", "model", "is_rf"}`. |
| `upload_sequence(slot, sequencer, sequence)` | Nothing. `sequence` is a dict in the layout of a sequence file. |
| `arm_sequencer`, `start_sequencer`, `stop_sequencer` | Nothing. |
| `start_all_sequencers()`, `stop_all_sequencers()` | Nothing. Start every armed sequencer together; stop every sequencer. |
| `delete_acquisition_data(slot, sequencer)` | Nothing. Clears what a sequencer acquired, keeping its acquisitions. |
| `store_scope_acquisition(slot, sequencer, name)` | Nothing. Moves the trace the module's scope recorded into an acquisition. |
| `get_sequencer_status(slot, sequencer)` | A dict: `status`, `state`, `exit_code`, `info_flags`, `warn_flags`, `err_flags`, `log`. |
| `wait_for_sequencer(slot, sequencer, timeout=10.0)` | The status once the sequencer is no longer running. |
| `get_acquisitions(slot, sequencer)` | A dict by acquisition name, as `qblox-instruments` returns it. Empty bins are NaN. |
| `check_error_queue()` | Nothing; raises if the queue held anything. |
| `set_reference_source(is_internal)` | Nothing. |
| `set_module_parameter(slot, parameter, index, value)`, `get_module_parameter(slot, parameter, index)` | Nothing, and a `float`. `parameter` is a `rfqontrol.qblox.ModuleParameter`: `OUTPUT_ATTENUATION`, `INPUT_ATTENUATION`, `INPUT_GAIN`, `DAC_OFFSET`, `OUTPUT_AMPLIFIER_OFFSET`, `INPUT_OFFSET`, `LO_FREQUENCY` or `LO_ENABLED`. |
| `get_sequencer_config(slot, sequencer)`, `get_scope_config(slot)` | A dict, as the cluster keeps it. |
| `update_sequencer_config(slot, sequencer, changes)`, `update_scope_config(slot, changes)` | Nothing. `changes` is a dict from JSON pointer to value: `{"/awg/0/nco/freq_hz": 50e6}`. |
| `get_io_channel_config(slot, channel)`, `update_io_channel_config(slot, channel, changes)` | The configuration of a channel of a [QTM](./qblox-compiler.md#the-qtm), a dict; `changes` is a dict from the name of a value to what to set it to: `{"out_mode": "high"}`. |
| `get_io_channel_scope_data(slot, channel)` | A list: what the scope of a channel of a QTM recorded since it was last read. |
| `get_channel_map(slot, sequencer)`, `get_acquisition_channel_map(slot, sequencer)` | A tuple of two lists: the channels of path 0 and of path 1. |
| `set_channel_map(slot, sequencer, channel_map)`, `set_acquisition_channel_map(slot, sequencer, channel_map)` | Nothing. `channel_map` is two lists, `([0], [1])`. |
| `prepare(instructions)`, `start(instructions)` | Nothing. `instructions` is one cluster's entry of what `compile` returned. |
| `wait_done(instructions, timeout=10.0)` | Nothing; raises if a sequencer is still running, or stopped on an error. |
| `get_results(instructions)` | A dict by acquisition label: `protocol`, `bin_mode`, `repetitions` and `values`: a list of `complex`, of `float` for a thresholded acquisition, a count of triggers or a `Timetag` (nanoseconds), of lists of `float` for a `TimetagTrace`, or a dict of `counts` and `occurrences` for a distribution of counts. See [Results](./qblox-compiler.md#results). |

## Run a program

`rfqontrol.compile(program, device_config, hardware_config, repetitions=1)` compiles an
[OpenQASM 3](./openqasm.md) program for the clusters of a hardware configuration. Each configuration
is a dict, or the text of a JSON or YAML file.

```python
from pathlib import Path

import rfqontrol
from rfqontrol.qblox import Cluster

compiled = rfqontrol.compile(
    Path("program.qasm").read_text(),
    Path("device.yaml").read_text(),
    Path("hardware.yaml").read_text(),
    repetitions=1024,
)
instructions = compiled["cluster0"]  # by cluster name

with Cluster.connect("192.168.0.2") as cluster:
    cluster.prepare(instructions)
    cluster.start(instructions)
    cluster.wait_done(instructions)
    results = cluster.get_results(instructions)
bits = results["c"]["values"]  # 0.0 or 1.0 for every repetition
```

For a register, `bit[2] c;`, the results are `c[0]` and `c[1]`, and
`rfqontrol.qblox.join_bits(results, "c")` is a list of one `int` for each repetition, with `c[0]` as
its lowest bit: see [the bits of a register](./qblox-compiler.md#the-bits-of-a-register).

The values of the program's [inputs](./openqasm.md#inputs) and the text of the
[files it includes](./openqasm.md#included-files) are keyword arguments of `compile` and of
`convert_to_schedule`:

```python
compiled = rfqontrol.compile(
    program, device, hardware, 1024,
    inputs={"theta": 0.5, "count": 3},
    includes={"mygates.inc": Path("mygates.inc").read_text()},
)
```

An input that is an array is given a list, with a list in it for each dimension after the first:
`inputs={"places": [3, 1, 2]}`.

`time_step`, another keyword argument of both, is how long [`1dt`](./openqasm.md#the-unit-dt) is, in
seconds: `rfqontrol.compile(program, device, hardware, time_step=1e-9)`. It is a number: `True` is a
`TypeError`.

`rfqontrol.parse(program)` returns the [syntax tree](./openqasm.md#the-syntax-tree) and
`rfqontrol.convert_to_schedule(program)` the [schedule](./schedule.md) the program is, to be run once:
set its `"repetitions"` before compiling it. `examples/run_program.py` runs a program file and counts
what each bit measured, and `examples/run_two_qubits.py` first sets the flux biases on an SPI rack.

## Set an SPI rack

`rfqontrol.spirack.SpiRack` sets and reads the currents and voltages of a
[Qblox SPI rack](./spi-rack.md).

```python
from rfqontrol.spirack import Ramp, SpiModuleType, SpiRack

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

`rfqontrol.twin.Twin` starts the [twin](./twin.md), a chip behind an emulated cluster and SPI
racks, for tests:

```python
from rfqontrol.qblox import Cluster
from rfqontrol.twin import Chip, Twin, Wiring

chip = Chip.from_file("chip.toml")
wiring = Wiring.from_file("wiring.toml")
with Twin.start(chip, wiring, seed=7) as twin:
    with Cluster.connect(twin.cluster_address, 5.0) as cluster:
        ...
    print(twin.rack_addresses)  # {"spi": "socket://127.0.0.1:..."}
```

A chip and a wiring are typed, frozen classes: `Chip`, `Transmon`, `Resonator`, `Coupler`,
`Wiring`, `Connector`, `Feedline`, `FluxLine` and `BiasLine`, made with the attributes the
[twin](./twin.md) reads, so a chip can be written in Python as well as read from a file. A class
that is made has been checked: an attribute it does not have, or of the wrong type, raises
`TypeError`, and a value out of its range raises `RfqontrolError` of the kind `ErrorKind.INVALID_INPUT`, so
no chip with a misspelled name or a t2 above twice its t1 exists to be started. `Chip.from_toml`,
`from_json`, `from_yaml` and `from_file`, and `Wiring`'s, check as they read, and `from_dict` and
`to_dict` take and give plain values. `PhaseDirection`, `ModuleType` and `TextFormat` are enums.

`Twin.start` takes the keywords `cluster`, `port`, `seed`, `modules` (a `ModuleType` by slot) and
`idn`. A chip and a wiring that do not fit, or an option that is refused, raise `RfqontrolError` of
the kind `ErrorKind.INVALID_INPUT`, and an instrument that cannot listen, as on a port in use, of the kind
`ErrorKind.CONNECTION`. The twin stops at the end of the `with`, at `stop()`, or once nothing refers to it.

## Compile a schedule

`rfqontrol.qblox.compile(schedule, hardware_config)` compiles a
[timed schedule](./timed-schedule.md) for the clusters of a
[hardware configuration](./qblox-compiler.md#hardware-configuration). Each argument is a dict, or
the text of a file: JSON for the schedule, JSON or YAML for the configuration. The result is a dict
by cluster name, with the settings of
[external local oscillators](./qblox-compiler.md#external-local-oscillators) under `"generic"` if
there are any.

```python
from pathlib import Path

from rfqontrol.qblox import Cluster, compile

compiled = compile(Path("schedule.json").read_text(), Path("hardware.yaml").read_text())
instructions = compiled["cluster0"]  # by cluster name

with Cluster.connect("192.168.0.2") as cluster:
    cluster.prepare(instructions)  # settings, programs, waveforms
    cluster.start(instructions)  # all sequencers together
    cluster.wait_done(instructions)
    for label, result in cluster.get_results(instructions).items():
        print(label, result["values"])
```

`compile` returns [the instructions](./qblox-compiler.md#compiled-instructions) as dicts, with
slots and sequencer indices as `int` keys. They survive `json.dumps` and `json.loads`: `prepare`,
`start`, `wait_done` and `get_results` take the dict, its JSON text, or what the text loads to.

`rfqontrol.compile_to_device(schedule, device_config)` compiles a [schedule](./schedule.md) of gates
to a timed schedule with a [device configuration](./device-configuration.md). Each argument is a dict,
or the text of a file: JSON for the schedule, JSON or YAML for the configuration. A device
configuration read with `json.load` may have `nan` where a value is not set.

```python
from rfqontrol import compile_to_device

timed = compile_to_device(Path("gates.json").read_text(), Path("device.yaml").read_text())
compiled = compile(timed, Path("hardware.yaml").read_text())
```

`examples/run_schedule.py` compiles and runs a schedule file and prints what it measured. With a
device configuration as its last argument, the schedule is one of gates.

A sequence with an acquisition, and what `get_acquisitions` returns for it:

```python
sequence = {
    "program": "move 0, R0\nacquire 0, R0, 100\nstop",
    "acquisitions": {"readout": {"num_bins": 10, "index": 0}},
}
# ...
acquisitions = cluster.get_acquisitions(4, 0)
bins = acquisitions["readout"]["acquisition"]["bins"]
bins["integration"]["path0"]  # ten floats
bins["avg_cnt"]               # ten ints
```

Every failing call raises `rfqontrol.RfqontrolError`. Its `kind` is an `rfqontrol.ErrorKind`: `CONNECTION`,
`TIMEOUT`, `PROTOCOL`, `INSTRUMENT`, `UNSUPPORTED`, `INVALID_INPUT`, `STOPPED` or `INTERNAL`.
Its `line` and `column` are where in the text of a program the failure is, from 1, or `None`.
An argument of the wrong type raises `TypeError`, as in any Python call: so does a schedule or a
configuration that is neither a dict nor text. `Cluster()` raises
it too: a cluster is made with `Cluster.connect`.

Calls release the interpreter lock while they wait for the cluster. Several threads may share a
`Cluster`; their calls run one at a time.
