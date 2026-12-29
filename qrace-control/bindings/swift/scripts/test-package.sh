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
# Unpacks the package beside a new program that depends on it, as a user does, and runs the example there, and
# the examples of the docs. The package is the archive given, or else one made now.
#
#   scripts/test-package.sh [archive]

set -eu

swift_dir=$(cd "$(dirname "$0")/.." && pwd)
archive=${1:-$("$swift_dir/scripts/build-package.sh")}
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
tar -xzf "$archive" -C "$work_dir"
mkdir -p "$work_dir/program/Sources/bell"
cd "$work_dir/program"
cp "$swift_dir"/../../crates/twin/twin/examples/data/* .
cat > Package.swift <<END
// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "program",
    platforms: [.macOS(.v14)],
    dependencies: [.package(path: "../qrace-control")],
    targets: [
        .executableTarget(name: "bell", dependencies: [.product(name: "QraceControl", package: "qrace-control")])
    ]
)
END

echo "The example:"
cp "$swift_dir/examples/bell.swift" Sources/bell/main.swift
swift run --quiet bell > output.txt
diff "$swift_dir/examples/bell.txt" output.txt
echo "ok"

echo "The other examples, on the emulator:"
cargo build --release --locked --package qrace-control-emulator --manifest-path "$swift_dir/../../Cargo.toml"
emulator=${CARGO_TARGET_DIR:-$swift_dir/../../target}/release/qrace-control-emulator
data=$swift_dir/../../crates/interface/rust/examples/data
emulators=""
trap 'kill $emulators 2>/dev/null || true; rm -rf "$work_dir"' EXIT

# Starts an emulator and leaves where it listens in `address`.
start_emulator() {
    listening=$(mktemp "$work_dir/listening.XXXXXX")
    "$emulator" "$@" >"$listening" &
    emulators="$emulators $!"
    tries=0
    until grep -q . "$listening"; do
        tries=$((tries + 1))
        [ "$tries" -le 100 ] || { echo "the emulator said nothing" >&2; exit 1; }
        sleep 0.1
    done
    address=$(awk 'NR == 1 { print $NF }' "$listening")
}

# Runs an example with its arguments; it must print the text given first.
run_example() {
    expected=$1
    cp "$swift_dir/examples/$2.swift" Sources/bell/main.swift
    shift 2
    swift run --quiet bell "$@" >output.txt
    grep -q "$expected" output.txt || { cat output.txt >&2; exit 1; }
    echo "ok"
}

start_emulator qblox --port 0 --module 2=qcm-rf --module 4=qrm-rf
run_example "q0: " run_schedule "$address" "$data/gates.json" "$data/hardware_config.json" \
    "$data/device_config.yaml"
start_emulator qblox --port 0
run_example "Sequencer 0 in slot 4: stopped" run_sequence "$address" 4 0 "$data/sequence.json"
start_emulator spirack --module 2=s4g
run_example "dac 0 of module 2: 0.0 A -> 0.001" set_spi_rack "$address" 2 S4g 0 1.5e-3
start_emulator spirack --module 2=s4g
port=$address
start_emulator qblox --port 0 --module 2=qcm-rf --module 4=qrm-rf --module 6=qcm
run_example "1024 shots" run_two_qubits "$address" "$port" 2 "$data/two_qubits.qasm" \
    "$data/two_qubits_device_config.json" "$data/two_qubits_hardware_config.json" 1.5e-3

echo "The examples of the docs:"
for page in "$swift_dir/README.md" "$swift_dir/../../docs/src/reference/swift.md"; do
    rm -f "$work_dir"/example*.swift
    awk -v folder="$work_dir" '
        /^```swift$/ { file = folder "/example" ++count ".swift"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e "$work_dir/example1.swift" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/example*.swift; do
        cp "$example" Sources/bell/main.swift
        output=$(swift run --quiet bell)
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok"
    done
done
