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
# Runs circuits on qrace-control's twin of a chip, with this package and that of qrace-control. This package is the
# archive given, or else one made now.
#
#   scripts/test-on-twin.sh [archive]

set -eu

dart_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$dart_dir/../.." && pwd)
archive=${1:-$("$dart_dir/scripts/build-package.sh")}
control_dir=$("$dart_dir/../scripts/find-control.sh")
control_archive=$("$control_dir/bindings/dart/scripts/build-package.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
tar -xzf "$archive" -C "$work_dir"
tar -xzf "$control_archive" -C "$work_dir"

mkdir -p "$work_dir/program/bin"
cp "$dart_dir/test-on-twin/twin_test.dart" "$work_dir/program/bin"
awk '/^```dart$/ { is_code = 1; next } /^```$/ { is_code = 0 } is_code' \
    "$repository_dir/docs/src/running-on-hardware.md" > "$work_dir/program/bin/example.dart"
cd "$work_dir/program"
cat > pubspec.yaml <<END
name: program
environment:
  sdk: ^3.8.0
dependencies:
  qrace:
    path: ../qrace
  qrace_control:
    path: ../qrace_control
END
dart pub get --offline
dart analyze --fatal-infos

cp "$repository_dir"/examples/twin/* .
dart run bin/twin_test.dart
echo "The example of the docs:"
dart run bin/example.dart > "$work_dir/example.txt"
cat "$work_dir/example.txt"
grep -q '^11: ' "$work_dir/example.txt"
