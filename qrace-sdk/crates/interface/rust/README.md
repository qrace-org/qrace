# qrace

Quantum circuits, and what runs them: one Rust crate for all of qrace's libraries.

```bash
cargo add qrace
cargo add qrace --features control,tuner
```

| Feature | Module | |
| --- | --- | --- |
| always | `qrace` | Builds, draws and simulates circuits, fits them to a device and sends them to one |
| `control` | `qrace::control` | Compiles OpenQASM 3 to pulses and plays them on instruments |
| `twin` | `qrace::twin` | The digital twin of the instruments, the wiring and the chip |
| `tuner` | `qrace::tuner` | Calibrates qubits and couplers |
