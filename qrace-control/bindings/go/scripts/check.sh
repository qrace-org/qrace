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

# Checks the code of the module and runs its tests, on the emulator and the twin.

set -eu

cd "$(dirname "$0")/.."
scripts/build-library.sh
# The tests start the emulator from target/release of this checkout.
env -u CARGO_TARGET_DIR cargo build --release --locked --manifest-path ../../Cargo.toml --package qrace-twin --bin qrace-instruments-emulator
unformatted=$(gofmt -l .)
[ -z "$unformatted" ] || { echo "gofmt would change $unformatted" >&2; exit 1; }
go vet ./...
go test -race ./...
