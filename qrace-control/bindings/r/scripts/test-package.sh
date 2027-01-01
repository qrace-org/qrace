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
# Installs the package as a user does, and runs the example, those of the docs and R's own check.
# The package is the archive given, or else one made now.
#
#   scripts/test-package.sh [archive]

set -eu

# R's check warns of a locale that is not of UTF-8.
export LC_ALL=C.UTF-8

r_dir=$(cd "$(dirname "$0")/.." && pwd)
archive=$(realpath "${1:-$("$r_dir/scripts/build-package.sh")}")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
mkdir "$work_dir/library" "$work_dir/data"
export R_LIBS="$work_dir/library"
Rscript -e 'install.packages(commandArgs(TRUE), lib = Sys.getenv("R_LIBS"), repos = NULL)' "$archive"
cd "$work_dir/data"
cp "$r_dir"/../../crates/twin/twin/examples/data/* .

echo "The example:"
Rscript "$r_dir/examples/bell.R" > output.txt
diff "$r_dir/examples/bell.txt" output.txt
echo "ok"

echo "The other examples, on the emulator:"
repository_dir=$(cd "$r_dir/../.." && pwd)
cargo build --release --locked --package qrace-twin --bin qrace-instruments-emulator --manifest-path "$repository_dir/Cargo.toml"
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

# Runs an example and checks that it prints what it should: run_example EXPECTED NAME ARGUMENT...
run_example() {
    expected=$1
    name=$2
    shift 2
    Rscript "$r_dir/examples/$name.R" "$@" > example.txt
    grep -q "$expected" example.txt || { cat example.txt >&2; exit 1; }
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

if ! tar -xzOf "$archive" qrace.control/DESCRIPTION | grep -q "^Packaged: [^;]*; qrace.control$"; then
    echo "The package names who built it" >&2
    exit 1
fi

echo "R's own check:"
R CMD check --no-manual --output="$work_dir" "$archive" > check.txt || { cat check.txt >&2; exit 1; }
# It takes a warning for no failure, such as a function with no page in the manual.
if grep "WARNING" check.txt; then
    cat check.txt >&2
    exit 1
fi
grep "^Status" check.txt
# It says nothing of the smaller faults of a page, such as a word in braces with no macro before them.
tar -xzf "$archive" -C "$work_dir"
Rscript -e 'for (page in commandArgs(TRUE)) print(tools::checkRd(page))' "$work_dir"/qrace.control/man/*.Rd > pages.txt
if [ -s pages.txt ]; then
    cat pages.txt >&2
    exit 1
fi
echo "ok"

echo "The examples of the docs:"
for page in "$r_dir/README.md" "$r_dir/../../docs/src/reference/r.md"; do
    rm -f "$work_dir"/example*.R
    awk -v folder="$work_dir" '
        /^```r$/ { file = folder "/example" ++count ".R"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e "$work_dir/example1.R" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/example*.R; do
        output=$(Rscript "$example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok"
    done
done
