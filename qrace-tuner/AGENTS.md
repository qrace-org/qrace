# Agents

Instructions for coding agents working in this repository.

- Read [CONTRIBUTING.md](./CONTRIBUTING.md): where code goes (Layout), how it is written (Code structure,
  Style), how it is checked (Checks) and how it is committed (Commits and changelog). They hold for agents as
  for people.
- Read [the design](./docs/src/design.md) for how the parts fit together, and [the reference](./docs/src/reference)
  and [the node's page](./docs/src/nodes) for the part you change.
- Keep the library's outside behaviour: its Rust API, its C ABI and header, its wrappers, the files it reads
  and writes, and what it sends to an instrument. A change to any of them is a changelog entry.
- rfqontrol is used through its public API only. What it lacks is added to rfqontrol, in its repository.
- Run `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and
  `cargo test --workspace --locked` before you commit, and the wrappers' checks when the C ABI or a wrapper
  changes.
