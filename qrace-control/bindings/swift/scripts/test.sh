#!/bin/sh
# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
#
# Builds the libraries and the emulator and runs the tests of the package. What Swift builds is kept apart for each system, as
# the folder may be shared with a container of another.

set -eu

cd "$(dirname "$0")/.."
scripts/build-libraries.sh
# The tests of sequencers and SPI racks run it.
cargo build --release --locked --package qrace-twin --bin qrace-instruments-emulator --manifest-path ../../Cargo.toml
swift test --scratch-path ".build/$(uname -s)" -Xswiftc -warnings-as-errors
