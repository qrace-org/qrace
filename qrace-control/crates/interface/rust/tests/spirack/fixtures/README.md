# Reference bytes

`reference.json` is what the Python reference, `qblox-instruments` 1.1.1 over `spirack` 0.2.12, sent
to the emulated rack (`qrace-instruments-emulator spirack`, an S4g at address 2 and a D5a at address 4) for
each operation, and what it returned. `tests/spirack/reference.rs` does the same operations and expects
the same bytes and values.
