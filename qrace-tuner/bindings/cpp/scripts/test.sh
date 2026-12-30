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
# Tests the package as a program has it, unpacked, on the twin of qrace-control's own package: the archive given, or else
# one built now.
#
#   scripts/test.sh [archive]

set -eu

cpp_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$cpp_dir/../.." && pwd)
archive=${1:-$("$cpp_dir/scripts/build-package.sh")}
control_dir=$("$cpp_dir/../scripts/find-control.sh")
control_archive=$("$control_dir/bindings/cpp/scripts/build-package.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
mkdir "$work_dir/tuner" "$work_dir/control"
tar -xzf "$archive" -C "$work_dir/tuner" --strip-components 1
tar -xzf "$control_archive" -C "$work_dir/control" --strip-components 1

export PKG_CONFIG_PATH="$work_dir/tuner/lib/pkgconfig:$work_dir/control/lib/pkgconfig"
# The libraries are to be found where the packages have them, and nowhere else.
unset LD_LIBRARY_PATH
flags=$(pkg-config --cflags --libs qrace-tuner qrace-twin)

# Compiles source files, with every warning an error, to a program in the work folder:
# compile <program> <source>...
compile() {
    program=$1
    shift
    # shellcheck disable=SC2086
    "${CXX:-c++}" -std=c++17 -Wall -Wextra -Wpedantic -Wconversion -Wshadow -Werror \
        "$@" -o "$work_dir/$program" $flags -pthread
}

# The files that the tests and the examples read.
cd "$repository_dir/crates/tuner/tests/chips/two_transmons"

if [ -z "${QRACE_SKIPS_TESTS:-}" ]; then
    echo "The tests:"
    compile tests "$cpp_dir/tests/main.cpp" "$cpp_dir/tests/second_unit.cpp"
    "$work_dir/tests"
fi

echo "The example:"
compile tune_qubit "$cpp_dir/examples/tune_qubit.cpp"
"$work_dir/tune_qubit" > "$work_dir/tune_qubit.txt"
grep -q '^rabi_oscillations: amp180 = ' "$work_dir/tune_qubit.txt"
echo "ok"

if [ -z "${QRACE_SKIPS_TESTS:-}" ]; then
    echo "The minimal backend:"
    compile backend "$repository_dir/examples/minimal-backend/cpp/backend.cpp"
    python3 "$repository_dir/examples/minimal-backend/check.py" "$work_dir/backend"
fi

echo "The examples of the docs:"
for page in "$cpp_dir/README.md" "$repository_dir/docs/src/reference/cpp.md"; do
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
