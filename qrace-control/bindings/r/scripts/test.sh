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
# Builds the package and the emulator, installs it in a folder of its own and runs the tests on it.

set -eu

r_dir=$(cd "$(dirname "$0")/.." && pwd)
archive=$("$r_dir/scripts/build-package.sh")
cargo build --release --locked --package qrace-twin --bin qrace-instruments-emulator --manifest-path "$r_dir/../../Cargo.toml"
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
export R_LIBS="$work_dir"
R CMD INSTALL --library="$work_dir" "$archive"

cd "$r_dir/tests"
for test in *.R; do
    echo "$test:"
    Rscript "$test"
done
