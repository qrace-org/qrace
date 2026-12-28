#!/bin/sh
# This code is part of rfqontrol-tuner.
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
# Unpacks the package beside a new program that depends on it, as a user does, and runs its tests, its example and
# those of the docs there, on the twin of rfqontrol's own package. The package is the archive given, or else one built
# now.
#
#   scripts/test.sh [archive]
#
# RFQONTROL_SOURCE is where rfqontrol's source is, if not the one that Cargo.toml names.

set -eu

swift_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$swift_dir/../.." && pwd)
archive=${1:-$("$swift_dir/scripts/build-package.sh")}
rfqontrol_dir=${RFQONTROL_SOURCE:-$("$swift_dir/../scripts/copy-rfqontrol.sh")}
rfqontrol_archive=$("$rfqontrol_dir/bindings/swift/scripts/build-package.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
tar -xzf "$archive" -C "$work_dir"
tar -xzf "$rfqontrol_archive" -C "$work_dir"

# Swift runs tests in the folder of their package, so the program is put where the files are that they read.
mkdir "$work_dir/chips" "$work_dir/data"
cp -R "$repository_dir/crates/tuner/tests/chips/two_transmons" "$work_dir/chips"
cp -R "$repository_dir/crates/tuner/tests/data/resonator_spectroscopy" "$work_dir/data"
cd "$work_dir/chips/two_transmons"
mkdir -p Sources/program Tests
cp -R "$swift_dir/tests" Tests/ProgramTests
cp "$swift_dir/examples/tune_qubit.swift" Sources/program/main.swift
cat > Package.swift <<END
// swift-tools-version: 6.0
import PackageDescription

let packages: [Target.Dependency] = [
    .product(name: "Rfqontrol", package: "rfqontrol"),
    .product(name: "RfqontrolTuner", package: "rfqontrol-tuner"),
]
let package = Package(
    name: "program",
    platforms: [.macOS(.v14)],
    dependencies: [.package(path: "../../rfqontrol"), .package(path: "../../rfqontrol-tuner")],
    targets: [
        .executableTarget(name: "program", dependencies: packages),
        .testTarget(name: "ProgramTests", dependencies: packages),
    ]
)
END

echo "The tests:"
swift test -Xswiftc -warnings-as-errors

echo "The example:"
swift run --quiet program > "$work_dir/output.txt"
grep -q '^rabi_oscillations: amp180 = ' "$work_dir/output.txt"
echo "ok"

echo "The minimal backend:"
cp "$repository_dir/examples/minimal-backend/swift/main.swift" Sources/program/main.swift
swift build --product program -Xswiftc -warnings-as-errors
python3 "$repository_dir/examples/minimal-backend/check.py" "$(swift build --show-bin-path)/program"

echo "The examples of the docs, with their Package.swift:"
awk '/^```text$/ { is_text = 1; next } /^```$/ { is_text = 0 } is_text' "$repository_dir/docs/src/reference/swift.md" |
    sed 's|path: "\.\./|path: "../../|g' > Package.swift
for page in "$swift_dir/README.md" "$repository_dir/docs/src/reference/swift.md"; do
    awk -v folder="$work_dir" '
        /^```swift$/ { count++; file = folder "/example" count ".swift"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e "$work_dir/example1.swift" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/example*.swift; do
        mv "$example" Sources/program/main.swift
        output=$(swift run --quiet program)
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok"
    done
done
