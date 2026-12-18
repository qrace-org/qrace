# rfqontrol for Python

The Python wrapper of [rfqontrol](../../README.md). It compiles timed schedules of pulses for a
Qblox cluster and runs them, and runs hand-written sequences.

```python
from pathlib import Path

from rfqontrol.qblox import Cluster, compile

instructions = compile(Path("schedule.json").read_text(), Path("hardware.yaml").read_text())["cluster0"]

with Cluster.connect("192.168.0.2", timeout=10.0) as cluster:
    cluster.prepare(instructions)
    cluster.start(instructions)
    cluster.wait_done(instructions)
    print(cluster.get_acquisitions(4, 0))  # slot 4, sequencer 0
```

## Develop

```shell
cargo build --release -p rfqontrol-emulator
uv run pytest
```

`uv run` builds the extension module with maturin. The tests start the emulator themselves.
