# qrace

Quantum circuits, and what runs them: build, draw and simulate circuits, compile them to pulses, play them on instruments, and
calibrate the chip. The name is read */kreɪs/*, and rhymes with "grace".

```bash
cargo add qrace
```

```rust
use qrace::{DrawOptions, QuantumCircuit, SimulationOptions, draw, simulate};

fn main() -> qrace::Result<()> {
    let mut circuit = QuantumCircuit::new(2, 2)?;
    circuit.h(0)?;
    circuit.cx(0, 1)?;
    circuit.measure(0, 0)?;
    circuit.measure(1, 1)?;
    print!("{}", draw(&circuit, &DrawOptions::default())?);

    let options = SimulationOptions { shots: 1000, ..SimulationOptions::default() };
    for (bits, count) in &simulate(&circuit, &options)?.counts {
        println!("{bits}: {count}");
    }
    Ok(())
}
```

## Features

`cargo add qrace --features control,twin,tuner` adds all of them. `twin` and `tuner` each add `control`.

| Feature | Module | What it does |
| --- | --- | --- |
| always | `qrace` | Builds, draws and simulates circuits, fits them to a device and sends them to one |
| `control` | `qrace::control` | Compiles OpenQASM 3 to pulses and plays them on Qblox instruments |
| `twin` | `qrace::twin` | The digital twin of the instruments, the wiring and the chip, to do all of it without hardware |
| `tuner` | `qrace::tuner` | Calibrates qubits and couplers |

[Documentation](https://qrace-org.github.io/qrace/latest/) · [API](https://docs.rs/qrace) ·
[Repository](https://github.com/qrace-org/qrace) · Apache License 2.0
