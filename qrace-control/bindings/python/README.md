# rfqontrol for Python

The Python wrapper of [rfqontrol](../../README.md). It runs hand-written sequences on a Qblox
cluster.

```python
from rfqontrol.qblox import Cluster

with Cluster.connect("192.168.0.2", timeout=10.0) as cluster:
    cluster.upload_sequence(2, 0, {"program": "wait 100\nstop"})
    cluster.arm_sequencer(2, 0)
    cluster.start_sequencer(2, 0)
    print(cluster.wait_for_sequencer(2, 0, timeout=10.0)["state"])
```

## Develop

```shell
cargo build --release -p rfqontrol-emulator
uv run pytest
```

`uv run` builds the extension module with maturin. The tests start the emulator themselves.
