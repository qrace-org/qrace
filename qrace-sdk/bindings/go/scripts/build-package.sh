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

# Puts the package together: an archive in packages/ of the module that a program depends on, with the library of each
# system in internal/native/, where scripts/build-library.sh puts it. Says where the archive is. In a release, the other
# components are added to it as folders.

set -eu

go_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$go_dir/../.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$repository_dir/Cargo.toml" | head -1)
archive="$go_dir/packages/qrace-go-$version.tar.gz"
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
package_dir="$work_dir/qrace-go"

mkdir -p "$go_dir/packages" "$package_dir/sdk/internal"
cd "$go_dir"
# Here the package is a module of its own, and in a release a folder of the one that has all components.
sed 's|^\(module .*\)/sdk$|\1|' go.mod > "$package_dir/go.mod"
cp README.md "$repository_dir/LICENSE" "$repository_dir/NOTICE" "$package_dir"
# The tests need the repository, and stay in it.
find . -maxdepth 1 -name '*.go' ! -name '*_test.go' -exec cp {} "$package_dir/sdk" \;
cp -R internal/failure internal/generated internal/native "$package_dir/sdk/internal"
"$go_dir/../scripts/pack-folder.sh" "$package_dir" "$archive"
echo "$archive"
