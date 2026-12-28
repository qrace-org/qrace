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

csharp_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$csharp_dir/../.." && pwd)
chip_dir="$repository_dir/crates/tuner/tests/chips/two_transmons"
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

if [ $# -gt 0 ]; then
    package_dir=$(cd "$1" && pwd)
else
    package_dir="$work_dir/packages"
    "$csharp_dir/scripts/build-library.sh"
    dotnet pack "$csharp_dir/src" --output "$package_dir"
    dotnet format "$csharp_dir/src" --no-restore --verify-no-changes
fi

rfqontrol_dir=${RFQONTROL_SOURCE:-$("$csharp_dir/../scripts/copy-rfqontrol.sh")}
"$rfqontrol_dir/bindings/csharp/scripts/build-libraries.sh"
dotnet pack "$rfqontrol_dir/bindings/csharp/src" --output "$work_dir/rfqontrol"

# A folder of its own for what is installed: one of the same version from before would be taken else.
export NUGET_PACKAGES="$work_dir/installed"
export RestoreAdditionalProjectSources="$package_dir;$work_dir/rfqontrol"

echo "The tests:"
dotnet test "$csharp_dir/tests" --logger "console;verbosity=normal"
dotnet format "$csharp_dir/tests" --no-restore --verify-no-changes

dotnet new console --framework net8.0 --no-restore --output "$work_dir/program"
dotnet add "$work_dir/program" package Placeholder.RfqontrolTuner --version 2026.12.0
dotnet add "$work_dir/program" package Placeholder.Rfqontrol --version 2026.12.0

# Builds a program with the installed packages.
build_program() {
    cp "$1" "$work_dir/program/Program.cs"
    dotnet build "$work_dir/program" --output "$work_dir/built" -warnaserror > "$work_dir/build.txt" ||
        { cat "$work_dir/build.txt" >&2; return 1; }
}

# Builds a program, and runs it in the folder of the test chip.
run_program() {
    build_program "$1"
    (cd "$chip_dir" && dotnet "$work_dir/built/program.dll")
}

echo "The example:"
run_program "$csharp_dir/examples/TuneQubit.cs" > "$work_dir/output.txt"
grep -q '^rabi_oscillations: amp180 = ' "$work_dir/output.txt"
echo "ok"

echo "The minimal backend:"
build_program "$repository_dir/examples/minimal-backend/csharp/Backend.cs"
python3 "$repository_dir/examples/minimal-backend/check.py" dotnet "$work_dir/built/program.dll"

echo "The examples of the docs:"
for page in "$csharp_dir/README.md" "$repository_dir/docs/src/reference/csharp.md"; do
    rm -f "$work_dir"/Example*.cs
    awk -v folder="$work_dir" '
        /^```csharp$/ { file = folder "/Example" ++count ".cs"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e "$work_dir/Example1.cs" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/Example*.cs; do
        output=$(run_program "$example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok"
    done
done
