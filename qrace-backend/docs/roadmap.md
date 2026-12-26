# Tergite Backend — Roadmap

What is planned, in the order it is to be done. The commit that finishes an item deletes it
here; one that finds a gap adds it. How the backend works today is in [design.md](./design.md).

## 1. A real device

rfqontrol's runs on clusters are checked against an emulator only, and rfqontrol-tuner has
tuned twins only: its prototype 15. Run a device's jobs and recalibrations with them, and
compare the counts and calibrations with those the device gave before.

## 2. Code that is its own tutorial

A page on Rust to read before the code is one more document that is not read. The code is to be
its own tutorial for a reader who knows Python, as the code of an article that teaches sorting
is: a function does one thing, its name says which, and a larger step is a few of them put
together.

- Rewrite each crate to that, behaviour and speed kept: the tests and the performance suite
  check it.
- Keep comments few and short, and only where Rust has what Python does not: a lifetime, the
  borrow checker, a trait, a pointer type, an `Option`, `unsafe`.
- Say so in `Readable code` of CONTRIBUTING and in AGENTS, in place of what they say of the
  page.
- Delete `docs/rust_for_python_readers.md` and the links to it.

## Open questions

- **What rfqontrol leaves to the backend.** A delay or a barrier on a frame that is not
  calibrated leaves no operation, and rfqontrol takes its name for a qubit's, so the backend
  converts such a circuit twice to have the pulse limits refuse it.
