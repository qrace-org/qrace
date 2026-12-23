# Tergite Backend — Roadmap

What is planned, in the order it is to be done. The commit that finishes an item deletes it
here; one that finds a gap adds it. How the backend works today is in [DESIGN.md](DESIGN.md).

## 1. A real device

rfqontrol's runs on clusters are checked against an emulator only, and rfqontrol-tuner has
tuned twins only: its prototype 15. Run a device's jobs and recalibrations with them, and
compare the counts and calibrations with those the device gave before.

## Open questions

- **What rfqontrol's errors do not say in parts.** The backend words its refusals from their
  details, so these are worded by rfqontrol's own reason, or differ: a frame frequency below 0 Hz
  has no detail, so such a job is refused as a circuit (422), not as beyond the pulse limits
  (400); a gate on one qubit twice within its definition, as `ccx $0, $0, $1`, a function
  given the wrong arguments in a gate's parameter, a name that is no waveform, an index of what
  is not a register and registers of different sizes have none either; an undeclared bit does
  not say whether a capture assigns it, nor `capture_v0` whether its result is kept.
- **What rfqontrol leaves to the backend.** A delay or a barrier on a frame that is not
  calibrated leaves no operation, and rfqontrol takes its name for a qubit's, so the backend
  converts such a circuit twice to have the pulse limits refuse it.
- **Another language.** The rest of the backend is a web service that waits on SQL and the
  network, where Python costs little. A rewrite in Rust would make it one binary, with no
  Python to install, and linked to rfqontrol directly. It is worth it only if installing or
  running the Python service is what hurts once the steps above are done.
