# qrace-twin

A digital twin of a quantum computer: its Qblox clusters, SPI racks, wiring and chip. A program runs on it as on the
instruments themselves, over the network.

```bash
cargo add qrace-twin
```

It is also the module `twin` of the crate [`qrace`](https://crates.io/crates/qrace), by its feature of that name.

```rust,no_run
use std::path::Path;

use qrace_twin::{Chip, Options, Twin, Wiring};

fn main() -> Result<(), qrace_twin::Error> {
    let chip = Chip::read(Path::new("chip.toml"))?;
    let wiring = Wiring::read(Path::new("wiring.toml"))?;

    let twin = Twin::start_with_options(chip, wiring, &Options::default())?;
    println!("Connect to the cluster at {}", twin.cluster.get_address());

    // The instruments answer for as long as `twin` is held.
    loop {
        std::thread::park();
    }
}
```

Or start it as a program of its own:

```bash
cargo install qrace-twin
qrace-twin --help
```

[Documentation](https://qrace-org.github.io/qrace/latest/control/reference/twin.html) · [API](https://docs.rs/qrace-twin) ·
[Repository](https://github.com/qrace-org/qrace) · Apache License 2.0
