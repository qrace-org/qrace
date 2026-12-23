# Tergite Backend — Roadmap

What is planned, in the order it is to be done. The commit that finishes an item deletes it
here; one that finds a gap adds it. How the backend works today is in [DESIGN.md](DESIGN.md).

## 1. A real device

rfqontrol's runs on clusters are checked against an emulator only, and rfqontrol-tuner has
tuned twins only: its prototype 15. Run a device's jobs and recalibrations with them, and
compare the counts and calibrations with those the device gave before.

## 2. Wheels of rfqontrol-tuner

Each release ships rfqontrol's wheel, but not rfqontrol-tuner's, which its extra installs from
git, with Rust, and which the installers therefore lack: a device installed from a package
cannot recalibrate. Ship its wheel with each release, and hold it in the installers.

## Open questions

- **Checks at upload.** Should the upload's checks call rfqontrol's parser, so that
  `openpulse` goes too? Then the API imports rfqontrol, and the core installs it.
- **Another language.** The rest of the backend is a web service that waits on SQL and the
  network, where Python costs little. A rewrite in Rust would make it one binary, with no
  Python to install, and linked to rfqontrol directly. It is worth it only if installing or
  running the Python service is what hurts once the steps above are done.
