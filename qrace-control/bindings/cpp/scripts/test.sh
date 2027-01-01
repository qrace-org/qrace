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
flags=$(pkg-config --cflags --libs qrace-twin)

# Compiles source files, with every warning an error, to a program in the work folder:
# compile <program> <source>...
compile() {
    program=$1
    shift
    # shellcheck disable=SC2086
    "${CXX:-c++}" -std=c++17 -Wall -Wextra -Wpedantic -Wconversion -Wshadow -Werror \
        "$@" -o "$work_dir/$program" $flags -pthread
}

if [ -z "${QRACE_SKIPS_TESTS:-}" ]; then
    repository_dir=$(cd "$cpp_dir/../.." && pwd)
    cargo build --release --locked --package qrace-twin --bin qrace-instruments-emulator --manifest-path "$repository_dir/Cargo.toml"

    echo "The tests:"
    compile tests "$cpp_dir/tests/main.cpp" "$cpp_dir/tests/second_unit.cpp"
    "$work_dir/tests"
fi

echo "The example:"
cd "$cpp_dir/../../crates/twin/twin/examples/data"
compile bell "$cpp_dir/examples/bell.cpp"
"$work_dir/bell" > "$work_dir/bell.txt"
diff "$cpp_dir/examples/bell.txt" "$work_dir/bell.txt"
echo "ok"

if [ -z "${QRACE_SKIPS_TESTS:-}" ]; then
    echo "The other examples, on the emulator:"
    emulator="${CARGO_TARGET_DIR:-$repository_dir/target}/release/qrace-instruments-emulator"
    data="$repository_dir/crates/interface/rust/examples/data"
    emulators=""
    trap 'kill $emulators 2>/dev/null || true; rm -rf "$work_dir"' EXIT

    # Starts an emulator in the background and leaves where it listens in $address.
    start_emulator() {
        output=$(mktemp "$work_dir/emulator.XXXXXX")
        "$emulator" "$@" > "$output" &
        emulators="$emulators $!"
        tries=0
        until [ "$(wc -l < "$output")" -ge 1 ]; do
            tries=$((tries + 1))
            [ "$tries" -le 100 ] || { echo "the emulator said nothing" >&2; exit 1; }
            sleep 0.1
        done
        address=$(sed -n '1s/.* //p' "$output")
    }

    # Compiles an example, runs it and checks that it prints what it should: run_example EXPECTED NAME ARGUMENT...
    run_example() {
        expected=$1
        name=$2
        shift 2
        compile "$name" "$cpp_dir/examples/$name.cpp"
        "$work_dir/$name" "$@" > "$work_dir/example.txt"
        grep -q "$expected" "$work_dir/example.txt" || { cat "$work_dir/example.txt" >&2; exit 1; }
        echo "ok"
    }

    start_emulator qblox --port 0 --module 2=qcm-rf --module 4=qrm-rf --module 6=qcm
    cluster=$address
    run_example "averaged: " run_sequence "$cluster" 4 0 "$data/sequence.json"
    run_example "q0: " run_schedule "$cluster" "$data/gates.json" "$data/hardware_config.json" "$data/device_config.yaml"
    # One emulator a program: its serial port cannot be opened again once it is closed.
    start_emulator spirack
    run_example "0 A -> 0.001" set_spi_rack "$address" 2 S4g 0 0.0015
    start_emulator spirack --module 2=s4g
    run_example "flux bias 1: " run_two_qubits "$cluster" "$address" 2 "$data/two_qubits.qasm" \
        "$data/two_qubits_device_config.json" "$data/two_qubits_hardware_config.json" 0.001 0.002
fi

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
