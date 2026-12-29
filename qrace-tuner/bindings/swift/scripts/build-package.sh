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
# Puts the package together: an archive in packages/ of the folder that a program depends on, with the library of this
# system and of each other that scripts/build-library.sh has built. Says where the archive is.

set -eu

swift_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$swift_dir/../.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$repository_dir/Cargo.toml" | head -1)
archive="$swift_dir/packages/qrace-tuner-swift-$version.tar.gz"
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
package_dir="$work_dir/qrace-tuner"

"$swift_dir/scripts/build-library.sh" >&2
mkdir -p "$swift_dir/packages" "$package_dir"
cd "$swift_dir"
cp -R Package.swift README.md Sources generated lib "$package_dir"
cp "$repository_dir/LICENSE" "$repository_dir/NOTICE" "$package_dir"
"$swift_dir/../scripts/pack-folder.sh" "$package_dir" "$archive"
echo "$archive"
