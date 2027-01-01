# Agents

Instructions for coding agents working on this component.

- Read [CONTRIBUTING.md](./CONTRIBUTING.md): where code goes (Layout), how it is written (Code structure,
  Style), how it is checked (Checks) and how it is committed (Commits and changelog). They hold for agents as
  for people.
- Read [the design](./docs/src/design.md) for how the parts fit together, and [the reference](./docs/src/reference)
  for the part you change.
- Write code that is its own tutorial for a reader who knows Python, as CONTRIBUTING's Readable code says: a
  function does one thing and its name says which, a larger step is a few of them put together, and a short
  comment only where Rust has what Python does not, such as a lifetime, a trait, `Arc`/`Mutex` or `unsafe`.
- Keep the library's outside behaviour: its Rust API, its C ABI and header, its wrappers, and what it sends to
  an instrument. A change to any of them is a changelog entry.
- What is sent to an instrument is snapshotted on the corpus in `tests/reference/backend_corpus`: rewrite the snapshot only for a
  change meant to change it, with a changelog entry. Run the performance suite by hand before and after a
  change that may touch speed or memory; it fails if a measure is more than a tenth worse than its baseline.
- A stage is compared with its Python reference on fixtures; regenerate them only when the reference itself
  changed, as CONTRIBUTING says.
- Run `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and
  `cargo test --workspace --locked` before you commit, and the wrappers' checks when the C ABI or the Rust API
  changes.
