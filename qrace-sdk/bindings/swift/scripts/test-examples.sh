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

# Runs the example, and those of the docs, in a new program that depends on the package. Its library is the one that
# scripts/build-library.sh built.

set -eu

swift_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$swift_dir/../.." && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
# Swift names a package for its folder.
ln -s "$swift_dir" "$work_dir/qrace"
mkdir -p "$work_dir/program/Sources/program"
cd "$work_dir/program"
cat > Package.swift <<END
// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "program",
    platforms: [.macOS(.v14)],
    dependencies: [.package(path: "../qrace")],
    targets: [
        .executableTarget(name: "program", dependencies: [.product(name: "Qrace", package: "qrace")])
    ]
)
END

echo "The example:"
cp "$swift_dir/examples/bell.swift" Sources/program/main.swift
swift run --quiet program > output.txt
diff "$swift_dir/examples/bell.txt" output.txt
echo "ok"

echo "The examples of the docs:"
for page in bindings/swift/README.md docs/src/getting-started.md docs/src/tutorial.md docs/src/reference/swift.md; do
    awk -v folder="$work_dir" '
        /^```swift$/ { file = folder "/example" ++count ".swift"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$repository_dir/$page"
    [ -e "$work_dir/example1.swift" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/example*.swift; do
        mv "$example" Sources/program/main.swift
        output=$(swift run --quiet program)
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok      $page"
    done
done
