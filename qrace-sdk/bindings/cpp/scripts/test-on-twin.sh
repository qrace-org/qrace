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

# Runs circuits on qrace-control's twin of a chip, with this package and that of qrace-control. This package is the
# archive given, or else one built now.
#
#   scripts/test-on-twin.sh [archive]

set -eu

cpp_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$cpp_dir/../.." && pwd)
archive=${1:-$("$cpp_dir/scripts/build-package.sh")}
control_dir=$("$cpp_dir/../scripts/find-control.sh")
control_archive=$("$control_dir/bindings/cpp/scripts/build-package.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
mkdir "$work_dir/qrace" "$work_dir/control"
tar -xzf "$archive" -C "$work_dir/qrace" --strip-components 1
tar -xzf "$control_archive" -C "$work_dir/control" --strip-components 1

export PKG_CONFIG_PATH="$work_dir/qrace/lib/pkgconfig:$work_dir/control/lib/pkgconfig"
unset LD_LIBRARY_PATH
flags=$(pkg-config --cflags --libs qrace qrace-twin)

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
