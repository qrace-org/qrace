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
# Tests the package as a program has it, unpacked: the archive given, or else one built now.
#
#   scripts/test.sh [archive]

set -eu

cpp_dir=$(cd "$(dirname "$0")/.." && pwd)
archive=${1:-$("$cpp_dir/scripts/build-package.sh")}
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
mkdir "$work_dir/package"
tar -xzf "$archive" -C "$work_dir/package" --strip-components 1

export PKG_CONFIG_PATH="$work_dir/package/lib/pkgconfig"
# The libraries are to be found where the package has them, and nowhere else.
unset LD_LIBRARY_PATH
flags=$(pkg-config --cflags --libs rfqontrol-twin)

# Compiles source files, with every warning an error, to a program in the work folder:
# compile <program> <source>...
compile() {
    program=$1
    shift
    # shellcheck disable=SC2086
    "${CXX:-c++}" -std=c++17 -Wall -Wextra -Wpedantic -Wconversion -Wshadow -Werror \
        "$@" -o "$work_dir/$program" $flags -pthread
}

echo "The tests:"
compile tests "$cpp_dir/tests/main.cpp" "$cpp_dir/tests/second_unit.cpp"
"$work_dir/tests"

echo "The example:"
cd "$cpp_dir/../../crates/twin/twin/examples/data"
compile bell "$cpp_dir/examples/bell.cpp"
"$work_dir/bell" > "$work_dir/bell.txt"
diff "$cpp_dir/examples/bell.txt" "$work_dir/bell.txt"
echo "ok"

echo "The examples of the docs:"
for page in "$cpp_dir/README.md" "$cpp_dir/../../docs/src/reference/cpp.md"; do
    awk -v folder="$work_dir" '
        /^```cpp$/ { file = folder "/example" ++count ".cpp"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e "$work_dir/example1.cpp" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/example*.cpp; do
        compile example "$example"
        output=$("$work_dir/example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        rm "$example"
        echo "ok"
    done
done
