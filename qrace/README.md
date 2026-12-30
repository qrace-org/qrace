# qrace

Quantum circuits, and what runs them: one Rust crate for all of qrace's libraries.

```bash
cargo add --git https://github.com/qrace-org/qrace --tag v2027.1.0-rc.5 qrace
cargo add --git https://github.com/qrace-org/qrace --tag v2027.1.0-rc.5 qrace --features control,tuner
```

| Feature | Module | |
| --- | --- | --- |
| always | `qrace` | Builds, draws and simulates circuits, fits them to a device and sends them to one |
| `control` | `qrace::control` | Compiles OpenQASM 3 to pulses and plays them on instruments |
| `twin` | `qrace::twin` | A simulated chip with its instruments |
| `tuner` | `qrace::tuner` | Calibrates qubits and couplers |
| `cloud` | `qrace::cloud` | Asks a cloud for its devices, bookings, projects and jobs |
