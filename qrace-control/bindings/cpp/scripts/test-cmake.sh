#!/bin/sh
# This code is part of rfqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
#
# Tests that CMake finds the package as a program has it, unpacked: the archive given, or else
# one built now. It needs CMake 3.16 or later, which the toolchain image does not have.
#
#   scripts/test-cmake.sh [archive]

set -eu

cpp_dir=$(cd "$(dirname "$0")/.." && pwd)
archive=${1:-$("$cpp_dir/scripts/build-package.sh")}
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
mkdir "$work_dir/package"
tar -xzf "$archive" -C "$work_dir/package" --strip-components 1

# The libraries are to be found where the package has them, and nowhere else.
unset LD_LIBRARY_PATH
cmake -S "$cpp_dir/tests" -B "$work_dir/build" -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_PREFIX_PATH="$work_dir/package"
cmake --build "$work_dir/build"

cargo build --release --locked --package rfqontrol-emulator --manifest-path "$cpp_dir/../../Cargo.toml"

echo "The tests:"
"$work_dir/build/tests"

echo "A program without the twin:"
"$work_dir/build/without_twin"

echo "The example:"
cd "$cpp_dir/../../crates/twin/twin/examples/data"
"$work_dir/build/bell" > "$work_dir/bell.txt"
diff "$cpp_dir/examples/bell.txt" "$work_dir/bell.txt"
echo "ok"
