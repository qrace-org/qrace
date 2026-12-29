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

# Runs build.sh on macOS, and makes the backend's installer.
#
#   tools/release/build-macos.sh <folder>

set -eu

root_dir=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$1/packages"
folder=$(cd "$1" && pwd)
"$root_dir/tools/release/build.sh" "$folder"

cd "$root_dir/qrace-backend"
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export VERSION
rm -f dist/*.pkg
pkg/macos/build.sh
cp dist/*.pkg "$folder/packages"
