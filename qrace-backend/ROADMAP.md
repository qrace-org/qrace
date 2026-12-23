# Tergite Backend — Roadmap

What is planned, in the order it is to be done. The commit that finishes an item deletes it
here; one that finds a gap adds it. How the backend works today is in [DESIGN.md](DESIGN.md).

## 1. A real device

rfqontrol's runs on clusters are checked against an emulator only, and rfqontrol-tuner has
tuned twins only: its prototype 15. Run a device's jobs and recalibrations with them, and
compare the counts and calibrations with those the device gave before.

## Open questions

- **What rfqontrol leaves to the backend.** A delay or a barrier on a frame that is not
  calibrated leaves no operation, and rfqontrol takes its name for a qubit's, so the backend
  converts such a circuit twice to have the pulse limits refuse it.
- **Another language.** The rest of the backend is a web service that waits on SQL and the
  network, where Python costs little. A rewrite in Rust would make it one binary, with no
  Python to install, and linked to rfqontrol directly. It is worth it only if installing or
  running the Python service is what hurts once the steps above are done.
