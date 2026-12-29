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

# Installs the package in a new project, as a user does, and runs the example there. The package is the
# one in the folder given, or else one packed now.
#
#   scripts/test-package.sh [folder]

set -eu

csharp_dir=$(cd "$(dirname "$0")/.." && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

if [ $# -gt 0 ]; then
    package_dir=$(cd "$1" && pwd)
else
    package_dir="$work_dir/packages"
    dotnet pack "$csharp_dir/src" --output "$package_dir"
fi

# A folder of its own for what is installed: one of the same version from before would be taken else.
export NUGET_PACKAGES="$work_dir/installed"
mkdir "$work_dir/bell"
cd "$work_dir/bell"
dotnet new console --framework net8.0 --no-restore
cp "$csharp_dir/examples/Bell.cs" Program.cs
cp "$csharp_dir"/../../crates/twin/twin/examples/data/* .
dotnet add package Qrace.Control --prerelease --source "$package_dir"
dotnet build
dotnet run --no-build > output.txt
diff "$csharp_dir/examples/Bell.txt" output.txt
echo "The example runs from the installed package."
