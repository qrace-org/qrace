# qrace-tuner for Python

The Python wrapper of qrace-tuner. It tunes the qubits of a chip, on real
instruments or on qrace-control's twin, and gives what each node measured as numpy arrays and what it found
as Python values. [The documentation](https://qrace-org.github.io/qrace/) has the rest.

A session takes the configurations as types of their own, read and checked in Rust as they are made, and
qrace-control's own hardware configuration; the twin is qrace-control's.

```python
from pathlib import Path

from qrace.control.qblox import HardwareConfig
from qrace.twin import Chip, Twin, Wiring
from qrace.tuner import DeviceConfig, NodeConfig, Session

chip = Path("crates/tuner/tests/chips/two_transmons")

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

## Develop

```shell
uv run pytest
uv run examples/tune_qubit.py
```

`uv run` builds the extension module with maturin, and qrace-control's Python package from the folder
beside this component. The tests start qrace-control's twin themselves.
