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

# Fetches the package for Swift of this version from GitHub, as a user does, and runs a program with all its parts.
#
#   tools/release/fetch-swift.sh

set -eu

root_dir=$(cd "$(dirname "$0")/../.." && pwd)
program_dir=$(mktemp -d)
trap 'rm -rf "$program_dir"' EXIT

mkdir -p "$program_dir/Sources/program"
# The manifest is the one that the documentation shows.
awk '/^\/\/ swift-tools-version/ { is_code = 1 } /^```$/ { is_code = 0 } is_code' "$root_dir/docs/src/installing.md" \
    > "$program_dir/Package.swift"
cp "$root_dir/tools/release/swift/main.swift" "$program_dir/Sources/program"
cd "$root_dir/qrace-tuner/crates/tuner/tests/chips/two_transmons"
swift run --package-path "$program_dir" --cache-path "$program_dir/cache" program
