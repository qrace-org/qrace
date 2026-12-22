# rfqontrol-tuner for Python

The Python wrapper of rfqontrol-tuner. It tunes the qubits of a chip, on real
instruments or on rfqontrol's twin, and gives what each node measured as numpy arrays and what it found
as Python values.

A session takes the configurations as types of their own, read and checked in Rust as they are made, and
rfqontrol's own hardware configuration; the twin is rfqontrol's.

```python
from pathlib import Path

from rfqontrol.qblox import HardwareConfig
from rfqontrol.twin import Chip, Twin, Wiring
from rfqontrol_tuner import DeviceConfig, NodeConfig, Session

chip = Path("crates/rfqontrol-tuner/tests/chips/two_transmons")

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

`uv run` builds the extension module with maturin, and rfqontrol's Python package at the commit the Rust
crates are built with. The tests start rfqontrol's twin themselves. Building from source fetches rfqontrol
from CNL's GitLab over SSH.
