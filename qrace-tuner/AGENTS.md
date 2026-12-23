# Agents

Instructions for coding agents working in this repository.

- Read [CONTRIBUTING.md](./CONTRIBUTING.md): where code goes (Layout), how it is written (Code structure,
  Style), how it is checked (Checks) and how it is committed (Commits and changelog). They hold for agents as
  for people.
- Read [the design](./docs/src/design.md) for how the parts fit together, and [the reference](./docs/src/reference)
  and [the node's page](./docs/src/nodes) for the part you change.
- Write for a reader who knows Python, as CONTRIBUTING's Readable code says: layers a reader can stop at,
  plain constructs, and a comment wherever a lifetime, `Arc`/`Mutex` or `unsafe` does the work.
- Keep the library's outside behaviour: its Rust API, its C ABI and header, its wrappers, the files it reads
  and writes, and what it sends to an instrument. A change to any of them is a changelog entry.
- rfqontrol is used through its public API only. What it lacks is added to rfqontrol, in its repository.
- What the nodes calibrate is snapshotted on the test chips: rewrite the snapshots only for a change meant to
  change it, with a changelog entry. Run the performance suite by hand before and after a change that may
  touch speed or memory; it fails if a measure is more than a tenth worse than its baseline.
- Run `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and
  `cargo test --workspace --locked` before you commit, and the wrappers' checks when the C ABI or a wrapper
  changes.
