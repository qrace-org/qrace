# Agents

Instructions for coding agents working in this repository.

- Read [CONTRIBUTING.md](./CONTRIBUTING.md): where code goes (Layout), how it is written (Code structure,
  Readable code, Style), how it is checked (Checks) and how it is committed (Commits and changelog). They hold
  for agents as for people.
- Read [the design](./docs/src/design.md) for how the parts fit together, and [the roadmap](./docs/src/roadmap.md)
  for what is built next.
- Write code that is its own tutorial for a reader who knows Python, as CONTRIBUTING's Readable code says:
  functions that do one thing, names that say which, plain constructs, and a short comment only where Rust has
  what Python does not. No page explains the code: the code does.
- Use Qiskit's names and argument order wherever it has them. A departure is listed in
  [the design](./docs/src/design.md#names).
- Keep the library's outside behaviour: its Rust API, the OpenQASM 3 it writes, what its simulator counts for a
  seed, and its diagrams. A change to any of them is a changelog entry.
- rfqontrol is used through its public API only. What it lacks is added to rfqontrol, in its repository.
- Run `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and
  `cargo test --workspace --locked` before you commit.
