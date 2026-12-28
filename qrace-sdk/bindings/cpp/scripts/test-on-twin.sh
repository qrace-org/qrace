#!/bin/sh
# This code is part of alqontrol.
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

# Runs circuits on rfqontrol's twin of a chip, with this package and that of rfqontrol, which is the commit
# in Cargo.toml, or the checkout that RFQONTROL_SOURCE names. This package is the archive given, or else one
# built now.
#
#   scripts/test-on-twin.sh [archive]

set -eu

cpp_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$cpp_dir/../.." && pwd)
archive=${1:-$("$cpp_dir/scripts/build-package.sh")}
rfqontrol_dir=${RFQONTROL_SOURCE:-$("$cpp_dir/../scripts/copy-rfqontrol.sh")}
rfqontrol_archive=$("$rfqontrol_dir/bindings/cpp/scripts/build-package.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
mkdir "$work_dir/alqontrol" "$work_dir/rfqontrol"
tar -xzf "$archive" -C "$work_dir/alqontrol" --strip-components 1
tar -xzf "$rfqontrol_archive" -C "$work_dir/rfqontrol" --strip-components 1

export PKG_CONFIG_PATH="$work_dir/alqontrol/lib/pkgconfig:$work_dir/rfqontrol/lib/pkgconfig"
unset LD_LIBRARY_PATH
flags=$(pkg-config --cflags --libs alqontrol rfqontrol-twin)

# Compiles a source file to a program in the work folder: compile <program> <source>
compile() {
    # shellcheck disable=SC2086
    "${CXX:-c++}" -std=c++17 -Wall -Wextra -Wpedantic -Wconversion -Wshadow -Werror \
        "$2" -o "$work_dir/$1" $flags -pthread
}

compile tests "$cpp_dir/tests-on-twin/main.cpp"
awk '/^```cpp$/ { is_code = 1; next } /^```$/ { is_code = 0 } is_code' \
    "$repository_dir/docs/src/running-on-hardware.md" > "$work_dir/example.cpp"
compile example "$work_dir/example.cpp"

cd "$repository_dir/examples/twin"
"$work_dir/tests"
echo "The example of the docs:"
"$work_dir/example" | tee "$work_dir/example.txt"
grep -q '^11: ' "$work_dir/example.txt"
