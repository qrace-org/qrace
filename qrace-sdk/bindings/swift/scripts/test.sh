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

# Builds the library and runs the tests of the package. What Swift builds is kept apart for each system, as the
# folder may be shared with a container of another.

set -eu

cd "$(dirname "$0")/.."
scripts/build-library.sh
# Tests wait for the stand-in server, and have a minute: it is compiled before they start.
cargo build --quiet --release --locked --package qrace-sdk-stand-in
swift test --scratch-path ".build/$(uname -s)" -Xswiftc -warnings-as-errors
