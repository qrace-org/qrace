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

# Builds the emulators of a cluster and of an SPI rack, which the tests connect to.

set -eu

java_dir=$(cd "$(dirname "$0")/.." && pwd)
cargo build --release --locked --package qrace-twin --bin qrace-instruments-emulator --manifest-path "$java_dir/../../Cargo.toml"
