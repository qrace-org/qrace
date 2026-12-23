# Agents

Instructions for coding agents working in this repository.

- Read [CONTRIBUTING.md](./CONTRIBUTING.md), its **Conventions** above all: where code goes
  (Layout), how it is written (Code structure, Style), and how it is committed (Commits and
  changelog). They hold for agents as for people.
- Read [docs/design.md](./docs/design.md) for how the parts fit together, and the [docs](./docs) for
  the part you change.
- Write for a reader who knows Python, as CONTRIBUTING's Readable code says: layers a reader can
  stop at, plain constructs, and a comment wherever a lifetime, `Arc` or `Mutex` does the work.
- Keep the backend's outside behaviour: its REST API, its events to MSS, its settings and
  files. A change to any of them is a changelog entry, under **Changed**.
- Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`
  and `cargo test --workspace --locked` before you commit.
- Keep speed and memory: before and after a change that may touch them, run the performance
  suite against a baseline of this machine, as [CONTRIBUTING.md](./CONTRIBUTING.md#before-a-merge-request)
  says.
