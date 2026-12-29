# qrace-backend — Roadmap

What is planned, in the order it is to be done. The commit that finishes an item deletes it
here; one that finds a gap adds it. How the backend works today is in [design.md](./design.md).

## 1. A real device

qrace-control's runs on clusters are checked against an emulator only, and qrace-tuner has
tuned twins only: its prototype 15. Run a device's jobs and recalibrations with them, and
compare the counts and calibrations with those the device gave before.

## Open questions

- **What qrace-control leaves to the backend.** A delay or a barrier on a frame that is not
  calibrated leaves no operation, and qrace-control takes its name for a qubit's, so the backend
  converts such a circuit twice to have the pulse limits refuse it.
