#!/bin/sh
# This code is part of alqontrol.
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

# Unpacks the package beside a new program that depends on it, as a user does, and runs the example there, and the
# examples of the docs. The package is the archive given, or else one made now of the library that
# scripts/build-library.sh built.
#
#   scripts/test-package.sh [archive]

set -eu

swift_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$swift_dir/../.." && pwd)
archive=${1:-$("$swift_dir/scripts/build-package.sh")}
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
tar -xzf "$archive" -C "$work_dir"
mkdir -p "$work_dir/program/Sources/program"
# The manifest is the one the reference shows, and only the path of the package may differ.
awk '/^\/\/ swift-tools-version/ { is_code = 1 } /^```$/ { is_code = 0 } is_code' \
    "$repository_dir/docs/src/reference/swift.md" > "$work_dir/program/Package.swift"
cd "$work_dir/program"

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
