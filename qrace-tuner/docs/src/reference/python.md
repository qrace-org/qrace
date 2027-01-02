# Python

The package binds the Rust crate with PyO3. It has a session, its runs and recorded datasets, and adds Python's idioms and no
behaviour. What a session takes is typed and checked once, in Rust: a configuration or a device state is a type of its own, read
from its text, a dict or a file and refused there if anything in it is wrong. What a node measured is numpy arrays; what it
found is a value and its standard error.

## Install

```shell
pip install "qrace[tuner]"
```

The package is imported as `qrace.tuner`. It needs Python 3.10 or later, and brings numpy and the package of qrace-control.

## Tune a qubit

A session takes qrace-control's own hardware configuration, `qrace.control.qblox.HardwareConfig`, and the twin is
qrace-control's, `qrace.twin.Twin`, started with its own `Chip` and `Wiring`:

```python
from pathlib import Path

from qrace.control.qblox import HardwareConfig
from qrace.twin import Chip, Twin, Wiring
from qrace.tuner import DeviceConfig, Event, NodeConfig, Progress, Session, Status

chip = Path("crates/tuner/tests/chips/two_transmons")

def report(event: Progress) -> None:
    if event.event is Event.FINISHED:
        print(event.node, event.run.fits, event.run.failures)

with (
    Twin.start(Chip.from_file(chip / "chip.toml"), Wiring.from_file(chip / "wiring.toml"),
               cluster="cluster0") as twin,
    Session.open(
        qubits=["q06"],
        device_config=DeviceConfig.from_file(chip / "device_config.toml"),
        node_config=NodeConfig.from_file(chip / "node_config.toml"),
        hardware_config=HardwareConfig.from_file(chip / "hardware.json"),
        clusters={"cluster0": twin.cluster_address},
    ) as session,
):
    runs = session.tune("rabi_oscillations", report)
    rabi = runs["rabi_oscillations"]
    print(rabi.fits["q06"]["amp180"].value)
    print(rabi.dataset["yq06"].values)  # complex128, one dimension per axis
    state = session.device_state
    print(state.transmons["q06"], state.statuses["q06"]["rabi_oscillations"] is Status.CALIBRATED)
    Path("results.json").write_text(state.to_json())
    Path("device.inc").write_text(session.device_file)
```

A coupler is tuned as a qubit is, with the SPI rack's configuration and port: the twin's rack is
`twin.rack_addresses["spi"]`.

```python
from qrace.tuner import SpiConfig

session = Session.open(
    qubits=["q06", "q07"],
    couplers=["q06_q07"],
    spi_config=SpiConfig.from_file(chip / "spi_config.toml"),
    spi_port=twin.rack_addresses["spi"],
    device_config=DeviceConfig.from_file(chip / "device_config.toml"),
    node_config=NodeConfig.from_file(chip / "node_config.toml"),
    hardware_config=HardwareConfig.from_file(chip / "hardware.json"),
    clusters={"cluster0": twin.cluster_address},
)
runs = session.tune("resonator_spectroscopy_vs_current")
print(session.device_state.couplers["q06_q07"]["control_resonator_crossing_points"])
```

How a coupler's node measures a part of its currents is set in the node configuration, as in Rust: `search`
and `coarse_stride` in the coupler's section, as [its page](../nodes/coupler-spectroscopy.md#the-search)
says.

| Name | Is |
| --- | --- |
| `DeviceConfig`, `NodeConfig`, `SpiConfig`, `DeviceState`, `Limits` | tergite-tuner's `device_config.toml`, `node_config.toml`, `spi_config.toml` and `results.json`, and [how far a session may go](session.md#limits), frozen. Each is read with `from_toml(text)`, `from_json(text)`, `from_dict(mapping)` or `from_file(path)`, by its extension, and written with `to_dict()` and `to_json()`; two are equal if what they hold is, and they pickle. `DeviceState.to_calibration_seed()` gives the seed file that qrace-runner starts from. |
| `DeviceState.transmons`, `.couplers`, `.statuses` | Each qubit's and coupler's values, and each element's `Status` by node. |
| `Session.open(*, qubits, device_config, hardware_config, clusters, ...)` | Opens a session. The arguments are the fields of [the session's configuration](c-abi.md#the-sessions-configuration): the documents above, qrace-control's `HardwareConfig`, names, a `start` `DeviceState`, an `output` path; `timeout` is in seconds. |
| `Session.tune(target, on_progress=None)` | Runs `target` and the nodes before it: each node's `NodeRun`, by name, in the order they ran. |
| `Session.run_node(node)` | Runs one node for every element: its `NodeRun`. |
| `Session.run_nodes(nodes, on_progress=None)` | Runs `nodes` in that order, for every element, whatever they depend on; one that fails a node is not run for the nodes after it: each node's `NodeRun`, in a list, as a node may be named twice. |
| `Session.stop()` | Ends a tune before its next node, and a coupler's node before its next current; from any thread, or from `on_progress`. |
| `Session.device_state`, `Session.device_file` | The device state, a `DeviceState` a later session may `start` from, and the device file. |
| `Session.close()` | Closes it once a call in hand returns; so does the end of a `with` block. |
| `NodeRun` | `node`, `dataset`, `fits` of each calibrated element, by name, and `failures`, a `TunerError` for each other one. |
| `Progress` | `event`, `Event.STARTED` or `Event.FINISHED`, `node`, `elements`, and the `run`, with its dataset, once finished. |
| `Dataset` | `axes` and `variables` by name, and `attributes`. An `Axis` has float64 `values`; a `Variable` has its `axes` and `values` of one dimension per axis, float64 or complex128. Arrays are read-only. |
| `read_dataset(path)`, `analyse(node, path, element)` | A recorded dataset, and one element's fits of it, with no instrument. |
| `TunerError` | Raised by every failing call. Its `kind` is an `ErrorKind`: `CONNECTION`, `TIMEOUT`, `PROTOCOL`, `INSTRUMENT`, `UNSUPPORTED`, `INVALID_INPUT`, `STOPPED`, `IO`, `ANALYSIS_FAILED` or `INTERNAL`. |

`ErrorKind`, `Status` and `Event` are `enum.Enum`s, each member's value its name in lower case. An argument
of the wrong type, or a keyword a call does not take, is a `TypeError`; a value Rust refuses, such as a qubit
the device configuration lacks or a timeout of 0, is a `TunerError` of kind `INVALID_INPUT`.

A call releases the GIL while it runs. An exception raised in `on_progress`, or an interrupt, stops a tune
after the node in hand, and a coupler's node before its next current; a qubit's node runs to its end. The
exception `tune` raises has `runs`, the `NodeRun` of each node that ended before it, by name. A call to the
session from `on_progress` raises a `TunerError` of kind `INVALID_INPUT`. Datasets cross as the bytes of
their arrays, so NaN and the infinities are kept.

## Why qrace-control's package

The tuner's Python package depends on qrace-control's, of the same version. A session
takes `qrace.control.qblox.HardwareConfig`, which a caller already has from qrace-control, rather than a hardware
configuration of its own; the twin is qrace-control's, already typed, rather than a second one. The two are
separate extension modules, so one cannot reach into the other's Rust value: the session checks that the
hardware configuration is a `qrace.control.qblox.HardwareConfig`, has it write its JSON, and reads that again as
qrace-control reads it. The JSON is the value qrace-control checked, crossing between two Rust libraries; no caller
writes it.

## Build from source

In a checkout, uv builds this package and that of qrace-control:

```shell
cd bindings/python
uv run pytest
uv run examples/tune_qubit.py
```
