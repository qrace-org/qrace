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

# Runs circuits on qrace-control's twin of a chip, with this package and that of qrace-control.

set -eu

csharp_dir=$(cd "$(dirname "$0")/.." && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

control_dir=$("$csharp_dir/../scripts/find-control.sh")
"$control_dir/bindings/csharp/scripts/build-libraries.sh"
dotnet pack "$control_dir/bindings/csharp/src" --output "$work_dir/packages"

# A folder of its own for the package of qrace-control: one of the same version from before would be taken else.
export NUGET_PACKAGES="$work_dir/installed"
export RestoreAdditionalProjectSources="$work_dir/packages"
dotnet test "$csharp_dir/tests-on-twin"
dotnet format "$csharp_dir/tests-on-twin" --no-restore --verify-no-changes
