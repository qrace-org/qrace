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

# Installs the package in projects as a user does, with rfqontrol's own for its twin, and there runs the tests, the
# example and those of the docs. The package is the one in the folder given, or else one built now.
#
#   scripts/test.sh [folder]
#
# RFQONTROL_SOURCE is where rfqontrol's source is, if not the one that Cargo.toml names.

set -eu

java_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$java_dir/../.." && pwd)
chip_dir="$repository_dir/crates/tuner/tests/chips/two_transmons"
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

if [ $# -gt 0 ]; then
    package_dir=$(cd "$1" && pwd)
else
    package_dir="$java_dir/packages"
    "$java_dir/scripts/build-library.sh"
    "$java_dir/gradlew" --project-dir "$java_dir" publish
fi

rfqontrol_dir=${RFQONTROL_SOURCE:-$("$java_dir/../scripts/copy-rfqontrol.sh")}
rfqontrol_dir=$(cd "$rfqontrol_dir" && pwd)
"$rfqontrol_dir/bindings/java/scripts/build-libraries.sh"
"$java_dir/gradlew" --project-dir "$rfqontrol_dir/bindings/java" publish

echo "The tests:"
"$java_dir/gradlew" --project-dir "$java_dir/tests" test \
    -Ppackages="$package_dir" -PrfqontrolPackages="$rfqontrol_dir/bindings/java/packages"

version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$java_dir/build.gradle.kts")
class_path="$package_dir/placeholder/rfqontrol-tuner/$version/rfqontrol-tuner-$version.jar"
class_path="$class_path:$rfqontrol_dir/bindings/java/packages/placeholder/rfqontrol/$version/rfqontrol-$version.jar"

# Runs a program with the two packages, in the folder of the test chip.
run_program() {
    (cd "$chip_dir" && java --enable-native-access=ALL-UNNAMED --class-path "$class_path" "$1")
}

echo "The example:"
run_program "$java_dir/examples/TuneQubit.java" > "$work_dir/output.txt"
grep -q '^rabi_oscillations: amp180 = ' "$work_dir/output.txt"
echo "ok"

echo "The minimal backend:"
python3 "$repository_dir/examples/minimal-backend/check.py" \
    java --enable-native-access=ALL-UNNAMED --class-path "$class_path" "$repository_dir/examples/minimal-backend/java/Backend.java"

echo "The examples of the docs:"
for page in "$java_dir/README.md" "$repository_dir/docs/src/reference/java.md"; do
    rm -f "$work_dir"/Example*.java
    awk -v folder="$work_dir" '
        /^```java$/ { file = folder "/Example" ++count ".java"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e "$work_dir/Example1.java" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/Example*.java; do
        output=$(run_program "$example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok"
    done
done
