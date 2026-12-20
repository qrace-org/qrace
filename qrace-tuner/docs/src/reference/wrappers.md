# Python and Go

The wrappers follow rfqontrol's: the Python one binds the Rust crate with PyO3, the Go one the
[C ABI](c-abi.md) with cgo. Each has a session, its runs, recorded datasets and rfqontrol's twin, and adds
its language's idioms and no behaviour. What a node measured is numpy arrays in Python and slices in Go;
what it found is a value and its standard error.

## Python

`bindings/python` is the package `rfqontrol_tuner`, which needs Python 3.10 and numpy. uv builds it with
maturin:

```shell
cd bindings/python
uv run pytest
uv run examples/tune_qubit.py
```

```python
from pathlib import Path

from rfqontrol_tuner import Progress, Session, Twin

chip = Path("crates/rfqontrol-tuner/tests/chips/two_transmons")
read = lambda name: (chip / name).read_text()

def report(event: Progress) -> None:
    if event.event == "finished":
        print(event.node, event.run.fits, event.run.failures)

with (
    Twin.start(read("chip.toml"), read("wiring.toml"), cluster="cluster0") as twin,
    Session.open(
        qubits=["q06"],
        device_config=read("device_config.toml"),
        node_config=read("node_config.toml"),
        hardware_config=read("hardware.json"),
        clusters={"cluster0": twin.cluster_address},
    ) as session,
):
    runs = session.tune("rabi_oscillations", report)
    rabi = runs["rabi_oscillations"]
    print(rabi.fits["q06"]["amp180"].value)
    print(rabi.dataset["yq06"].values)  # complex128, one dimension per axis
    print(session.results["transmons"]["q06"])
    Path("device.inc").write_text(session.device_file)
```

| Name | Is |
| --- | --- |
| `Session.open(*, qubits, device_config, hardware_config, clusters, ...)` | Opens a session. The arguments are the fields of [the session's JSON](c-abi.md#the-sessions-json); `timeout` is in seconds. |
| `Session.tune(target, on_progress=None)` | Runs `target` and the nodes before it: each node's `NodeRun`, by name, in the order they ran. |
| `Session.run_node(node)` | Runs one node for every element: its `NodeRun`. |
| `Session.stop()` | Ends a tune before its next node; from any thread, or from `on_progress`. |
| `Session.results`, `Session.device_file` | The device state as `results.json`'s value, and the device file. |
| `Session.close()` | Closes it; so does the end of a `with` block. |
| `NodeRun` | `node`, `dataset`, `fits` of each calibrated element, by name, and `failures`, a `TunerError` for each other one. |
| `Progress` | `event`, "started" or "finished", `node`, `elements`, and the `run` once finished. |
| `Dataset` | `axes` and `variables` by name, and `attributes`. An `Axis` has float64 `values`; a `Variable` has its `axes` and `values` of one dimension per axis, float64 or complex128. |
| `read_dataset(path)`, `analyse(node, path, element)` | A recorded dataset, and one element's fits of it, with no instrument. |
| `Twin.start(chip, wiring, *, cluster="cluster", seed=None, ...)` | Starts rfqontrol's twin: `cluster_address`, `rack_addresses`, `stop()`. |
| `TunerError` | Raised by every failing call. Its `kind` is `connection`, `timeout`, `protocol`, `instrument`, `unsupported`, `invalid_input`, `stopped`, `io`, `analysis_failed` or `internal`. |

A call releases the GIL while it runs. An exception raised in `on_progress`, or an interrupt, stops the tune
after the node in hand, and is raised from `tune`. A call to the session from `on_progress` raises a
`TunerError` of kind `invalid_input`.

## Go

`bindings/go` is the module `github.com/chalmersnextlabs/rfqontrol-tuner/bindings/go`: the package `tuner`,
and `twin` beside it. Both link the shared library in `target/release`, which `twin` needs built with its
feature:

```shell
cargo build --release -p rfqontrol-tuner-ffi --features twin
cd bindings/go
go test ./...
go run ./examples/tune_qubit
```

```go
started, err := twin.Start(chip, wiring, twin.Options{Cluster: "cluster0"})
if err != nil {
	return err
}
defer started.Stop()
addresses, err := started.Addresses()
if err != nil {
	return err
}
session, err := tuner.Open(tuner.Config{
	Qubits:         []string{"q06"},
	DeviceConfig:   deviceConfig,
	NodeConfig:     nodeConfig,
	HardwareConfig: hardware, // JSON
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
```

| Name | Is |
| --- | --- |
| `Open(Config)` | Opens a session. `Config`'s fields are those of the session's JSON; `Timeout` is a `time.Duration`. |
| `(*Session).Tune(target, onProgress)` | Runs `target` and the nodes before it: each node's `*Run`, in the order they ran. On failure, those that ended before it. |
| `(*Session).RunNode(node)` | Runs one node for every element. |
| `(*Session).Stop()` | Ends a tune before its next node; from any goroutine, or from `onProgress`. |
| `(*Session).Results()`, `ResultsJSON()`, `DeviceFile()` | The device state, as a `*Results` or as `results.json`'s text, and the device file. |
| `(*Session).Close()` | Closes it, once a call in hand returns. |
| `Run` | `Node`, `Dataset`, `Fits` of each calibrated element, and `Failures`, an `*Error` for each other one. |
| `Progress` | `Event`, "started" or "finished", `Node`, `Elements`, and the `Run` once finished, with no dataset yet. |
| `Dataset` | `Axes` and `Variables` by name, and `Attributes`. A `Variable` has its `Axes`, their `Shape`, and its values in C order: `Real`, or `Complex` for I and Q. |
| `ReadDataset(path)`, `Analyse(node, path, element)` | A recorded dataset, and one element's fits of it. |
| `twin.Start(chip, wiring, twin.Options)` | Starts rfqontrol's twin: `Addresses()`, `Stop()`. |
| `*Error` | Returned by every failing call; `errors.Is(err, &tuner.Error{Kind: tuner.Stopped})` tests its kind. |

A session's calls run one at a time; `onProgress` runs on the goroutine that called `Tune`. A panic in it
stops the tune after the node in hand, and goes on once `Tune` has stopped. A call to the session from
`onProgress` returns an `*Error` of kind `InvalidInput`.
