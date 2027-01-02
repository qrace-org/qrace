# qrace-tuner

Calibrates the qubits and couplers of a chip, on the instruments or on their digital twin.

```bash
cargo add qrace-tuner qrace-control
```

It is also the module `tuner` of the crate [`qrace`](https://crates.io/crates/qrace), by its feature of that name.

```rust,no_run
use std::collections::BTreeMap;
use std::fs::read_to_string;
use std::path::Path;

use qrace_control::qblox::HardwareConfig;
use qrace_tuner::{DeviceConfig, NodeConfig, Session, SessionConfig};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut session = Session::open(SessionConfig {
        qubits: vec!["q06".to_owned()],
        couplers: Vec::new(),
        spi: None,
        spi_port: None,
        device: DeviceConfig::read(Path::new("device_config.toml"))?,
        nodes: NodeConfig::read(Path::new("node_config.toml"))?,
        hardware: HardwareConfig::from_json_or_yaml(&read_to_string("hardware.json")?)?,
        clusters: BTreeMap::from([("cluster0".to_owned(), "192.168.0.2".to_owned())]),
        start: None,
        output: None,
        timeout: SessionConfig::DEFAULT_TIMEOUT,
        depends_on: BTreeMap::new(),
        limits: None,
    })?;

    for (node, run) in session.tune("rabi_oscillations")? {
        println!("{node}: {:?}", run.fits["q06"]);
    }
    println!("{}", session.get_device_file()?);
    Ok(())
}
```

The configurations of [a chip to try it with](https://github.com/qrace-org/qrace/tree/main/qrace-tuner/crates/tuner/tests/chips/two_transmons)
are in the repository.

[Documentation](https://qrace-org.github.io/qrace/latest/tuner/design.html) · [API](https://docs.rs/qrace-tuner) ·
[Repository](https://github.com/qrace-org/qrace) · Apache License 2.0
