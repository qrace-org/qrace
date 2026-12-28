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
#
# Unpacks the package beside a new program that depends on it, as a user does, and runs the example there, as it
# is and compiled, and the examples of the docs. The package is the archive given, or else one made now.
#
#   scripts/test-package.sh [archive]

set -eu

dart_dir=$(cd "$(dirname "$0")/.." && pwd)
archive=${1:-$("$dart_dir/scripts/build-package.sh")}
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
tar -xzf "$archive" -C "$work_dir"
mkdir -p "$work_dir/program/bin"
cd "$work_dir/program"
cat > pubspec.yaml <<END
name: program
environment:
  sdk: ^3.8.0
dependencies:
  alqontrol:
    path: ../alqontrol
END
dart pub get --offline

echo "The example:"
cp "$dart_dir/example/bell.dart" bin
dart run bin/bell.dart > output.txt
diff "$dart_dir/example/bell.txt" output.txt
echo "ok"

echo "The example, compiled:"
mkdir compiled
# The package may have the library of several systems.
echo "import 'dart:ffi'; void main() => print(Abi.current());" > bin/system.dart
system=$(dart run bin/system.dart)
dart compile exe bin/bell.dart -o compiled/bell
cp "$work_dir"/alqontrol/lib/src/native/$system/* compiled
rm -rf "$work_dir/alqontrol/lib"
compiled/bell > output.txt
diff "$dart_dir/example/bell.txt" output.txt
echo "ok"
tar -xzf "$archive" -C "$work_dir"

echo "The examples of the docs:"
docs_dir="$dart_dir/../../docs/src"
for page in "$dart_dir/README.md" "$docs_dir/getting-started.md" "$docs_dir/tutorial.md" "$docs_dir/reference/dart.md"; do
    rm -f bin/example*.dart
    awk '
        /^```dart$/ { file = "bin/example" ++count ".dart"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e bin/example1.dart ] || { echo "$page has no example" >&2; exit 1; }
    dart analyze --fatal-infos
    for example in bin/example*.dart; do
        output=$(dart run "$example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok"
    done
done
