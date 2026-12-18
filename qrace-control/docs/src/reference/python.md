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
    print(error.kind, error)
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

`Cluster` has the methods of the [Rust API](./qblox-cluster.md#the-api), under the same names.
Timeouts are seconds, as floats, and default to 10.

| Python | Returns |
| --- | --- |
| `Cluster.connect(address, timeout=10.0)` | A `Cluster`; also a context manager that closes itself. |
| `close()` | Nothing. Closing twice does nothing. |
| `get_identity()` | A dict: `manufacturer`, `model`, `serial`, `firmware_version`, `scpi_version`. |
| `get_modules()` | A dict from slot, an `int`, to `{"slot", "model", "is_rf"}`. |
| `upload_sequence(slot, sequencer, sequence)` | Nothing. `sequence` is a dict in the layout of a sequence file. |
| `arm_sequencer`, `start_sequencer`, `stop_sequencer` | Nothing. |
| `get_sequencer_status(slot, sequencer)` | A dict: `status`, `state`, `exit_code`, `info_flags`, `warn_flags`, `err_flags`, `log`. |
| `wait_for_sequencer(slot, sequencer, timeout=10.0)` | The status once the sequencer is no longer running. |
| `get_acquisitions(slot, sequencer)` | A dict by acquisition name, as `qblox-instruments` returns it. Empty bins are NaN. |
| `check_error_queue()` | Nothing; raises if the queue held anything. |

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

Every failing call raises `rfqontrol.RfqontrolError`. Its `kind` is one of `"connection"`,
`"timeout"`, `"protocol"`, `"instrument"`, `"unsupported"`, `"invalid_input"` and `"internal"`.
An argument of the wrong type raises `TypeError`, as in any Python call. `Cluster()` raises
it too: a cluster is made with `Cluster.connect`.

Calls release the interpreter lock while they wait for the cluster. Several threads may share a
`Cluster`; their calls run one at a time.
