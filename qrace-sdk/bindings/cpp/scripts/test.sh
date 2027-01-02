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

# Tests the package as a program has it, unpacked: the archive given, or else one built now.
#
#   scripts/test.sh [archive]

set -eu

cpp_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$cpp_dir/../.." && pwd)
archive=${1:-$("$cpp_dir/scripts/build-package.sh")}
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
mkdir "$work_dir/package"
tar -xzf "$archive" -C "$work_dir/package" --strip-components 1

export PKG_CONFIG_PATH="$work_dir/package/lib/pkgconfig"
# The library is to be found where the package has it, and nowhere else.
unset LD_LIBRARY_PATH
flags=$(pkg-config --cflags --libs qrace)

standard=c++17

# Compiles source files for the standard, with every warning an error, to a program in the work folder:
# compile <program> <source>...
compile() {
    program=$1
    shift
    # shellcheck disable=SC2086
    "${CXX:-c++}" "-std=$standard" -Wall -Wextra -Wpedantic -Wconversion -Wshadow -Werror \
        "$@" -o "$work_dir/$program" $flags -pthread
}

if [ -z "${QRACE_SKIPS_TESTS:-}" ]; then
    echo "The tests:"
    compile tests "$cpp_dir/tests/main.cpp" "$cpp_dir/tests/second_unit.cpp"
    "$work_dir/tests" "$repository_dir"

    echo "What a notebook shows:"
    compile notebook -D__CLING__ "-I$cpp_dir/tests/notebook" "$cpp_dir/tests/notebook/main.cpp"
    "$work_dir/notebook"
    echo "ok"

    echo "What is to be refused by the compiler:"
    # C++20 has a character type that C++17 does not.
    for standard in c++17 c++20; do
        printf '#include <qrace.hpp>\nint main() { qrace::QuantumCircuit circuit(1); circuit.%s; }\n' \
            'rz(0.5, 0)' > "$work_dir/right.cpp"
        compile right "$work_dir/right.cpp"
        for call in 'rz(0, 0.5)' 'h(true)' "h('1')" "h(L'1')" "h(u8'1')" 'barrier(std::string("01"))' 'power(0.5)' \
            'measure(0.5, 0)' 'append("rz", {0}, {0.5})'; do
            printf '#include <qrace.hpp>\nint main() { qrace::QuantumCircuit circuit(1); circuit.%s; }\n' \
                "$call" > "$work_dir/wrong.cpp"
            if compile wrong "$work_dir/wrong.cpp" 2> /dev/null; then
                echo "circuit.$call compiles in $standard" >&2
                exit 1
            fi
            echo "ok      $standard: circuit.$call"
        done
    done
fi

standard=c++17

echo "The example:"
compile bell "$cpp_dir/examples/bell.cpp"
"$work_dir/bell" > "$work_dir/bell.txt"
diff "$cpp_dir/examples/bell.txt" "$work_dir/bell.txt"
echo "ok"

echo "The example, built by CMake:"
if command -v cmake > /dev/null; then
    mkdir "$work_dir/project"
    cp "$cpp_dir/examples/bell.cpp" "$work_dir/project"
    awk '/^```cmake$/ { is_code = 1; next } /^```$/ { is_code = 0 } is_code' \
        "$repository_dir/docs/src/reference/cpp.md" > "$work_dir/project/CMakeLists.txt"
    cmake -S "$work_dir/project" -B "$work_dir/project/build" -DCMAKE_PREFIX_PATH="$work_dir/package" > /dev/null
    cmake --build "$work_dir/project/build" > /dev/null
    "$work_dir/project/build/bell" > "$work_dir/bell.txt"
    diff "$cpp_dir/examples/bell.txt" "$work_dir/bell.txt"
    echo "ok"
else
    echo "skipped: there is no CMake here"
fi

echo "The examples of the docs:"
for page in bindings/cpp/README.md docs/src/getting-started.md docs/src/tutorial.md docs/src/reference/cpp.md; do
    awk -v folder="$work_dir" '
        /^```cpp$/ { file = folder "/example" ++count ".cpp"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$repository_dir/$page"
    [ -e "$work_dir/example1.cpp" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/example*.cpp; do
        compile example "$example"
        output=$("$work_dir/example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        rm "$example"
        echo "ok      $page"
    done
done
