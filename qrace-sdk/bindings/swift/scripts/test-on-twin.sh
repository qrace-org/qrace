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

# Runs circuits on qrace-control's twin of a chip, with this package and that of qrace-control. The library of this one
# is the one that scripts/build-library.sh built.

set -eu

swift_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$swift_dir/../.." && pwd)
control_dir=$("$swift_dir/../scripts/find-control.sh")
"$control_dir/bindings/swift/scripts/build-libraries.sh"
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
# Swift names a package for its folder.
ln -s "$swift_dir" "$work_dir/qrace"
ln -s "$control_dir/bindings/swift" "$work_dir/$(basename "$control_dir")"

mkdir -p "$work_dir/program/Sources/tests" "$work_dir/program/Sources/example"
cp "$swift_dir/tests-on-twin/Package.swift" "$work_dir/program"
cp "$swift_dir/tests-on-twin/main.swift" "$work_dir/program/Sources/tests"
awk '/^```swift$/ { is_code = 1; next } /^```$/ { is_code = 0 } is_code' \
    "$repository_dir/docs/src/running-on-hardware.md" > "$work_dir/program/Sources/example/main.swift"

cd "$repository_dir/examples/twin"
swift run --quiet --package-path "$work_dir/program" tests
echo "The example of the docs:"
swift run --quiet --package-path "$work_dir/program" example > "$work_dir/example.txt"
cat "$work_dir/example.txt"
grep -q '^11: ' "$work_dir/example.txt"
