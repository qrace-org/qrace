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

# Runs the tests of the package, on the emulator and the twin.

set -eu

cd "$(dirname "$0")/.."
cargo build --release --locked --package qrace-twin --bin qrace-instruments-emulator --manifest-path ../../Cargo.toml
export QRACE_INSTRUMENTS_EMULATOR="${CARGO_TARGET_DIR:-$(cd ../.. && pwd)/target}/release/qrace-instruments-emulator"
uv run --locked --python 3.12 pytest
