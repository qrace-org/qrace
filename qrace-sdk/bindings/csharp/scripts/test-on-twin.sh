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

# Runs circuits on rfqontrol's twin of a chip, with this package and that of rfqontrol, which is the commit
# in Cargo.toml, or the checkout that RFQONTROL_SOURCE names.

set -eu

csharp_dir=$(cd "$(dirname "$0")/.." && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

rfqontrol_dir=${RFQONTROL_SOURCE:-$("$csharp_dir/../scripts/copy-rfqontrol.sh")}
"$rfqontrol_dir/bindings/csharp/scripts/build-libraries.sh"
dotnet pack "$rfqontrol_dir/bindings/csharp/src" --output "$work_dir/packages"

# A folder of its own for the package of rfqontrol: one of the same version from before would be taken else.
export NUGET_PACKAGES="$work_dir/installed"
export RestoreAdditionalProjectSources="$work_dir/packages"
dotnet test "$csharp_dir/tests-on-twin"
dotnet format "$csharp_dir/tests-on-twin" --no-restore --verify-no-changes
