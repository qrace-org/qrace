# rfqontrol-tuner for Python

The Python wrapper of rfqontrol-tuner. It tunes the qubits of a chip, on real
instruments or on rfqontrol's twin, and gives what each node measured as numpy arrays and what it found
as Python values.

```python
from pathlib import Path

from rfqontrol_tuner import Session, Twin

chip = Path("crates/rfqontrol-tuner/tests/chips/two_transmons")
read = lambda name: (chip / name).read_text()

with Twin.start(read("chip.toml"), read("wiring.toml"), cluster="cluster0") as twin:
    with Session.open(
        qubits=["q06"],
        device_config=read("device_config.toml"),
        node_config=read("node_config.toml"),
        hardware_config=read("hardware.json"),
        clusters={"cluster0": twin.cluster_address},
    ) as session:
        runs = session.tune("rabi_oscillations")
        print(runs["qubit_01_spectroscopy"].fits["q06"]["frequency"].value)
        print(runs["rabi_oscillations"].dataset["yq06"].values.shape)
        print(session.device_file)
```

## Develop

```shell
uv run pytest
uv run examples/tune_qubit.py
```

`uv run` builds the extension module with maturin. The tests start the twin themselves. The package always
includes rfqontrol's twin. Building it from source fetches rfqontrol from CNL's GitLab over SSH.
