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
# Checks the code of the package, unpacks it beside a new program that depends on it, as a user does, and runs its
# tests, its example and those of the docs there, on the twin of rfqontrol's own package. The package is the archive
# given, or else one built now.
#
#   scripts/test.sh [archive]
#
# RFQONTROL_SOURCE is where rfqontrol's source is, if not the one that Cargo.toml names.

set -eu

dart_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$dart_dir/../.." && pwd)
cd "$dart_dir"
dart pub get --offline
dart format --output none --set-exit-if-changed lib/*.dart lib/src/*.dart example test \
    "$repository_dir/examples/minimal-backend/dart"

archive=${1:-$(scripts/build-package.sh)}
rfqontrol_dir=${RFQONTROL_SOURCE:-$(../scripts/copy-rfqontrol.sh)}
rfqontrol_archive=$("$rfqontrol_dir/bindings/dart/scripts/build-package.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
tar -xzf "$archive" -C "$work_dir"
tar -xzf "$rfqontrol_archive" -C "$work_dir"

mkdir -p "$work_dir/program/bin"
cd "$work_dir/program"
cat > pubspec.yaml <<END
name: program
environment:
  sdk: ^3.8.0
dependencies:
  rfqontrol:
    path: ../rfqontrol
  rfqontrol_tuner:
    path: ../rfqontrol_tuner
END
cp "$dart_dir/analysis_options.yaml" .
cp -R "$dart_dir/test" .
cp "$dart_dir/example/tune_qubit.dart" "$repository_dir/examples/minimal-backend/dart/backend.dart" bin

# Copies the examples of a page of the docs to bin/<name><number>.dart.
copy_examples() {
    awk -v file_start="bin/$2" '
        /^```dart$/ { count++; file = file_start count ".dart"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$1"
    [ -e "bin/${2}1.dart" ] || { echo "$1 has no example" >&2; exit 1; }
}

copy_examples "$dart_dir/README.md" readme
copy_examples "$repository_dir/docs/src/reference/dart.md" reference
dart pub get --offline
dart analyze --fatal-infos

# The files that the tests and the examples read, where the page of the docs looks for them.
mkdir -p chips data
cp -R "$repository_dir/crates/tuner/tests/chips/two_transmons" chips
cp -R "$repository_dir/crates/tuner/tests/data/resonator_spectroscopy" data
program_dir=$PWD
cd chips/two_transmons

for test in "$program_dir"/test/*_test.dart; do
    echo "$(basename "$test"):"
    dart run "$test"
done

echo "The example, compiled:"
mkdir "$program_dir/compiled"
# The package may have the library of several systems.
echo "import 'dart:ffi'; void main() => print(Abi.current());" > "$program_dir/bin/system.dart"
system=$(dart run "$program_dir/bin/system.dart")
dart compile exe "$program_dir/bin/tune_qubit.dart" -o "$program_dir/compiled/tune_qubit"
cp "$work_dir"/rfqontrol*/lib/src/native/"$system"/* "$program_dir/compiled"
"$program_dir/compiled/tune_qubit" > "$work_dir/output.txt"
grep -q '^rabi_oscillations: amp180 = ' "$work_dir/output.txt"
echo "ok"

echo "The minimal backend:"
python3 "$repository_dir/examples/minimal-backend/check.py" dart run "$program_dir/bin/backend.dart"

echo "The examples of the docs:"
for example in "$program_dir"/bin/readme*.dart "$program_dir"/bin/reference*.dart; do
    output=$(dart run "$example")
    [ -n "$output" ] || { echo "$(basename "$example") prints nothing" >&2; exit 1; }
    echo "ok"
done
