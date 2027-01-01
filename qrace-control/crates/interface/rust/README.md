# qrace-control

Compiles OpenQASM 3 programs to pulses, plays them on Qblox clusters, and sets the currents and voltages of SPI racks.

```bash
cargo add qrace-control
```

It is also the module `control` of the crate [`qrace`](https://crates.io/crates/qrace), by its feature of that name.

```rust,no_run
use std::fs::read_to_string;
use std::time::Duration;

use qrace_control::compile;
use qrace_control::qblox::{Cluster, HardwareConfig};
use qrace_control::schedule::QuantumDevice;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let timeout = Duration::from_secs(10);
    let program = read_to_string("program.qasm")?;
    let device = QuantumDevice::from_json_or_yaml(&read_to_string("device.yaml")?)?;
    let hardware = HardwareConfig::from_json_or_yaml(&read_to_string("hardware.yaml")?)?;

    let compiled = compile(&program, 1024, &device, &hardware)?;
    let instructions = &compiled.clusters["cluster0"];

    let mut cluster = Cluster::connect("192.168.0.2", timeout)?;
    cluster.prepare(instructions)?;
    cluster.start(instructions)?;
    cluster.wait_done(instructions, timeout)?;
    println!("{:?}", cluster.get_results(instructions)?);
    Ok(())
}
```

Without instruments, run it on [`qrace-twin`](https://crates.io/crates/qrace-twin).

[Documentation](https://qrace-org.github.io/qrace/latest/control/design.html) · [API](https://docs.rs/qrace-control) ·
[Repository](https://github.com/qrace-org/qrace) · Apache License 2.0
