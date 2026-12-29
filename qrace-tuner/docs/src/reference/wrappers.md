# Python and Go

The wrappers follow qrace-control's: the Python one binds the Rust crate with PyO3, the Go one the
[C ABI](c-abi.md) with cgo. Each has a session, its runs and recorded datasets, and adds its language's
idioms and no behaviour. What a session takes is typed and checked once, in Rust: a configuration or a
device state is a type of its own, read from its text, a dict or a file and refused there if anything in it
is wrong, and no call takes text or JSON a caller assembles. What a node measured is numpy arrays in Python
and slices in Go; what it found is a value and its standard error.

## Python

`bindings/python` is the package `qrace-tuner`, imported as `qrace.tuner`, which needs Python 3.10, numpy and qrace-control's own
Python package, `qrace-control`, of the same version. uv builds both with maturin:

```shell
cd bindings/python
uv run pytest
uv run examples/tune_qubit.py
```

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
session = Session.open(
    qubits=["q06", "q07"],
    couplers=["q06_q07"],
    spi_config=SpiConfig.from_file(chip / "spi_config.toml"),
    spi_port=twin.rack_addresses["spi"],
    device_config=DeviceConfig.from_file(chip / "device_config.toml"),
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
| `DeviceConfig`, `NodeConfig`, `SpiConfig`, `DeviceState` | tergite-tuner's `device_config.toml`, `node_config.toml`, `spi_config.toml` and `results.json`, frozen. Each is read with `from_toml(text)`, `from_json(text)`, `from_dict(mapping)` or `from_file(path)`, by its extension, and written with `to_dict()` and `to_json()`; two are equal if what they hold is, and they pickle. `DeviceState.to_calibration_seed()` gives the seed file that qrace-backend starts from. |
| `DeviceState.transmons`, `.couplers`, `.statuses` | Each qubit's and coupler's values, and each element's `Status` by node. |
| `Session.open(*, qubits, device_config, hardware_config, clusters, ...)` | Opens a session. The arguments are the fields of [the session's configuration](c-abi.md#the-sessions-configuration): the documents above, qrace-control's `HardwareConfig`, names, a `start` `DeviceState`, an `output` path; `timeout` is in seconds. |
| `Session.tune(target, on_progress=None)` | Runs `target` and the nodes before it: each node's `NodeRun`, by name, in the order they ran. |
| `Session.run_node(node)` | Runs one node for every element: its `NodeRun`. |
| `Session.run_nodes(nodes, on_progress=None)` | Runs `nodes` in that order, for every element, whatever they depend on; one that fails a node is not run for the nodes after it: each node's `NodeRun`, in a list, as a node may be named twice. |
| `Session.stop()` | Ends a tune before its next node; from any thread, or from `on_progress`. |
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

### Why qrace-control's package

The tuner's Python package depends on qrace-control's, of the same version. A session
takes `qrace.control.qblox.HardwareConfig`, which a caller already has from qrace-control, rather than a hardware
configuration of its own; the twin is qrace-control's, already typed, rather than a second one. The two are
separate extension modules, so one cannot reach into the other's Rust value: the session checks that the
hardware configuration is a `qrace.control.qblox.HardwareConfig`, has it write its JSON, and reads that again as
qrace-control reads it. The JSON is the value qrace-control checked, crossing between two Rust libraries; no caller
writes it.

## Go

`bindings/go` is the module `github.com/qrace-org/qrace/qrace-tuner/bindings/go`: the package `tuner`,
and `twin` beside it. Both link the shared library in `target/release`, which `twin` needs built with its
feature:

```shell
cargo build --release -p qrace-tuner-ffi --features twin
cd bindings/go
go test ./...
go run ./examples/tune_qubit
```

```go
chip, err := twin.ReadChip("chip.toml")
// ... wiring, err := twin.ReadWiring("wiring.toml"), each error checked
started, err := twin.Start(chip, wiring, twin.Options{Cluster: "cluster0"})
if err != nil {
	return err
}
defer started.Stop()
addresses, err := started.Addresses()
if err != nil {
	return err
}
deviceConfig, err := tuner.ReadDeviceConfig("device_config.toml")
// ... nodeConfig, hardwareConfig with ReadNodeConfig and ReadHardwareConfig
session, err := tuner.Open(tuner.Config{
	Qubits:         []string{"q06"},
	DeviceConfig:   deviceConfig,
	NodeConfig:     nodeConfig,
	HardwareConfig: hardwareConfig,
	Clusters:       map[string]string{"cluster0": addresses.Cluster},
})
if err != nil {
	return err
}
defer session.Close()
runs, err := session.Tune("rabi_oscillations", func(event tuner.Progress) {
	fmt.Println(event.Event, event.Node, event.Elements)
})
if err != nil {
	return err
}
rabi := runs[2]
fmt.Println(rabi.Fits["q06"]["amp180"].Value)
fmt.Println(rabi.Dataset.Variables["yq06"].Complex) // in C order over Shape
state, err := session.DeviceState()
fmt.Println(state.Statuses()["q06"]["rabi_oscillations"] == tuner.Calibrated)
```

A coupler takes `Config.Couplers`, `SPIConfig` and `SPIPort`, the twin's being `addresses.Racks["spi"]`.

| Name | Is |
| --- | --- |
| `DeviceConfig`, `NodeConfig`, `SPIConfig`, `HardwareConfig`, `DeviceState` | The documents, held by the library, which checked them as they were made: `ParseX(text, format)` and `ReadX(path)` by its extension; `NewHardwareConfig` takes qrace-control's own `qblox.HardwareConfig`. They cannot change; `JSON()` and `MarshalJSON` write them, and `DeviceState.CalibrationSeed()` the seed file that qrace-backend starts from. A zero value is none, which `Open` refuses where one is needed. |
| `(DeviceState).Transmons()`, `Couplers()`, `Statuses()` | Each qubit's and coupler's values, and each element's `Status` by node, `Calibrated` or `NotCalibrated`. |
| `Open(Config)` | Opens a session. `Config`'s fields are those of [the session's configuration](c-abi.md#the-sessions-configuration); `Timeout` is a `time.Duration`. |
| `(*Session).Tune(target, onProgress)` | Runs `target` and the nodes before it: each node's `*Run`, in the order they ran. On failure, those that ended before it. |
| `(*Session).RunNode(node)` | Runs one node for every element. |
| `(*Session).RunNodes(nodes, onProgress)` | Runs `nodes` in that order, for every element, whatever they depend on; one that fails a node is not run for the nodes after it. Returns as `Tune`. |
| `(*Session).Stop()` | Ends a tune before its next node; from any goroutine, or from `onProgress`. |
| `(*Session).DeviceState()`, `DeviceFile()` | The device state, which a later session's `Config.Start` takes, and the device file. |
| `(*Session).Close()` | Closes it, once a call in hand returns. |
| `Run` | `Node`, `Dataset`, `Fits` of each calibrated element, and `Failures`, an `*Error` for each other one. |
| `Progress` | `Event`, `Started` or `Finished`, `Node`, `Elements`, and the `Run`, with its dataset, once finished. |
| `Dataset` | `Axes` and `Variables` by name, and `Attributes`. A `Variable` has its `Axes`, their `Shape`, and its values in C order: `Real`, or `Complex` for I and Q. |
| `ReadDataset(path)`, `Analyse(node, path, element)` | A recorded dataset, and one element's fits of it. |
| `twin.ReadChip`, `twin.ReadWiring` (and `Parse`, `New`) | qrace-control's chip and wiring of a twin, checked by the library. |
| `twin.Start(chip, wiring, twin.Options)` | Starts qrace-control's twin: `Addresses()`, `Stop()`. `Options.Modules` is a `twin.ModuleType` by slot. |
| `*Error` | Returned by every failing call; `errors.Is(err, &tuner.Error{Kind: tuner.Stopped})` tests its kind. |

A session's calls run one at a time; `onProgress` runs on the goroutine that called `Tune`. A panic in it
stops the tune after the node in hand, and goes on once `Tune` has stopped. A call to the session from
`onProgress` returns an `*Error` of kind `InvalidInput`; `Close` from it closes the session as `Tune`
returns. A nil `*Session` is closed. Datasets and fits are copied out of the library's arrays as they are,
NaN and the infinities included.

### Why not qrace-control's Go module

qrace-control's Go module has `qblox.HardwareConfig`, `twin.Chip` and `twin.Wiring` of its own, but the tuner's
module does not import it. Its packages link qrace-control's libraries by their paths in this repository,
which a copy in the module cache does not have, and the module is not published at its path; the tuner's
would only build with a `replace` to a checkout of this repository. So the tuner's library
reads the hardware configuration, the chip and the wiring itself, as qrace-control does, and its Go packages
hold them as handles. `NewHardwareConfig`, `twin.NewChip` and `twin.NewWiring` take qrace-control's Go values, as
the `json.Marshaler`s they are, so a program that has them passes them on, and the library checks them again.

### The shared library

The packages link `libqrace_tuner_ffi` in `target/release`, with that folder as the program's run path,
so a program built in the repository finds it there. Rebuild it after changing the Rust code: `go build`
does not. A program run elsewhere needs the library beside it and a run path to it, given when building:

```shell
CGO_LDFLAGS="-Wl,-rpath,@executable_path" go build ./...   # macOS; $ORIGIN on Linux
```

or a library path when running (`DYLD_LIBRARY_PATH` on macOS, `LD_LIBRARY_PATH` on Linux). The module
reaches the header and the library by their paths in this repository, so another module uses it with a
`replace` directive to a checkout, not with `go get`, until it is published.
