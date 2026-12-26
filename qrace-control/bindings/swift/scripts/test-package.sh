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
    dependencies: [.package(path: "../rfqontrol")],
    targets: [
        .executableTarget(name: "bell", dependencies: [.product(name: "Rfqontrol", package: "rfqontrol")])
    ]
)
END

echo "The example:"
cp "$swift_dir/examples/bell.swift" Sources/bell/main.swift
swift run --quiet bell > output.txt
diff "$swift_dir/examples/bell.txt" output.txt
echo "ok"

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
