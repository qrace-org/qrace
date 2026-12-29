# qrace-control for Python

The Python wrapper of [qrace-control](https://qrace-org.github.io/qrace/). It compiles OpenQASM 3 programs and schedules
for a Qblox cluster and runs them, runs hand-written sequences, sets SPI racks and starts the twin.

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
instructions = compiled.clusters["cluster0"]

with Cluster.connect("192.168.0.2", timeout=10.0) as cluster:
    cluster.prepare(instructions)
    cluster.start(instructions)
    cluster.wait_done(instructions)
    print(cluster.get_results(instructions))  # an AcquisitionResult by label
```

Every type is qrace-control's own Rust one, checked where it is made or read: see
[the documentation](https://qrace-org.github.io/qrace/).

## Develop

```shell
cargo build --release -p qrace-control-emulator
uv run pytest
```

`uv run` builds the extension module with maturin. The tests start the emulator themselves.
