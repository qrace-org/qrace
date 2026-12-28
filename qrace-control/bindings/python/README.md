# rfqontrol for Python

The Python wrapper of [rfqontrol](../../README.md). It compiles OpenQASM 3 programs and schedules
for a Qblox cluster and runs them, runs hand-written sequences, sets SPI racks and starts the twin.

```python
from pathlib import Path

import rfqontrol
from rfqontrol import DeviceConfig
from rfqontrol.qblox import Cluster, HardwareConfig

compiled = rfqontrol.compile(
    Path("program.qasm").read_text(),
    DeviceConfig.from_file("device.yaml"),
    HardwareConfig.from_file("hardware.yaml"),
    repetitions=1024,
)
instructions = compiled.clusters["cluster0"]

with Cluster.connect("192.168.0.2", timeout=10.0) as cluster:
    cluster.prepare(instructions)
    cluster.start(instructions)
    cluster.wait_done(instructions)
    print(cluster.get_results(instructions))  # an AcquisitionResult by label
```

Every type is rfqontrol's own Rust one, checked where it is made or read: see
[the reference](../../docs/src/reference/python.md).

## Develop

```shell
cargo build --release -p rfqontrol-emulator
uv run pytest
```

`uv run` builds the extension module with maturin. The tests start the emulator themselves.
