# qrace-control for Python

The Python wrapper of [qrace-control](https://qrace-org.github.io/qrace/). It compiles OpenQASM 3 programs and schedules
for a Qblox cluster and runs them, runs hand-written sequences, sets SPI racks and starts the twin.

> Install it with `pip install "qrace[control]"`.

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
[the reference](https://qrace-org.github.io/qrace/latest/control/reference/python.html).

How to build and test it is in [the repository](https://github.com/qrace-org/qrace).
