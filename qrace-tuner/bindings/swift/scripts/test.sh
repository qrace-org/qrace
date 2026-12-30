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
# Builds the library, and runs the tests, the example and those of the docs in a new program that depends on the package,
# on the twin of qrace-control's own package.

set -eu

swift_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$swift_dir/../.." && pwd)
"$swift_dir/scripts/build-library.sh"
control_dir=$("$swift_dir/../scripts/find-control.sh")
"$control_dir/bindings/swift/scripts/build-libraries.sh"
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
# Swift names a package for its folder.
ln -s "$swift_dir" "$work_dir/qrace-tuner"
ln -s "$control_dir/bindings/swift" "$work_dir/$(basename "$control_dir")"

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
    .product(name: "QraceControl", package: "qrace-control"),
    .product(name: "QraceTuner", package: "qrace-tuner"),
]
let package = Package(
    name: "program",
    platforms: [.macOS(.v14)],
    dependencies: [.package(path: "../../qrace-control"), .package(path: "../../qrace-tuner")],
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

echo "The examples of the docs:"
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
