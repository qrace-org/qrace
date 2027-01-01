# qrace-tuner for Python

The Python wrapper of qrace-tuner. It tunes the qubits of a chip, on real
instruments or on qrace-control's twin, and gives what each node measured as numpy arrays and what it found
as Python values. [The documentation](https://qrace-org.github.io/qrace/latest/tuner/reference/wrappers.html) has the rest.

> Install it with `pip install "qrace[tuner]"`.

A session takes the configurations as types of their own, read and checked in Rust as they are made, and
qrace-control's own hardware configuration; the twin is qrace-control's.

The files of a chip to try it with are in the repository: `git clone https://github.com/qrace-org/qrace.git`.

```python
from pathlib import Path

from qrace.control.qblox import HardwareConfig
from qrace.twin import Chip, Twin, Wiring
from qrace.tuner import DeviceConfig, NodeConfig, Session

chip = Path("qrace/qrace-tuner/crates/tuner/tests/chips/two_transmons")

with Twin.start(
    Chip.from_file(chip / "chip.toml"), Wiring.from_file(chip / "wiring.toml"), cluster="cluster0"
) as twin:
    with Session.open(
        qubits=["q06"],
        device_config=DeviceConfig.from_file(chip / "device_config.toml"),
        node_config=NodeConfig.from_file(chip / "node_config.toml"),
        hardware_config=HardwareConfig.from_file(chip / "hardware.json"),
        clusters={"cluster0": twin.cluster_address},
    ) as session:
        runs = session.tune("rabi_oscillations")
        print(runs["qubit_01_spectroscopy"].fits["q06"]["frequency"].value)
        print(runs["rabi_oscillations"].dataset["yq06"].values.shape)
        print(session.device_state.to_json())
        print(session.device_file)
```

How to build and test it is in [the repository](https://github.com/qrace-org/qrace).
