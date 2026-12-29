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
# Puts the package together: an archive in packages/ that install.packages takes, with the libraries of this
# system and of each other that scripts/build-libraries.sh has built. Says where the archive is.

set -eu

r_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$r_dir/../.." && pwd)
# R takes numbers only: a candidate has the version it is a candidate for.
version=$(sed -n 's/^version = "\([0-9.]*\).*"/\1/p' "$repository_dir/Cargo.toml" | head -1)
archive="$r_dir/packages/qrace.control_$version.tar.gz"
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
package_dir="$work_dir/qrace.control"

"$r_dir/scripts/build-libraries.sh" >&2
mkdir -p "$r_dir/packages" "$package_dir/tools" "$package_dir/inst"
cd "$r_dir"
cp -R NAMESPACE R man src "$package_dir"
cp -R native "$package_dir/tools/native"
cp generated/*/*.R "$package_dir/R"
cp generated/*/*.c "$package_dir/src"
cp "$repository_dir/crates/interface/c/include/qrace_control.h" "$package_dir/src"
cp "$repository_dir/crates/twin/c/include/qrace_twin.h" "$package_dir/src"
# R installs what is in inst/ as it is.
cp "$repository_dir/LICENSE" "$repository_dir/NOTICE" "$package_dir/inst"
sed "s/@version@/$version/" DESCRIPTION.in > "$package_dir/DESCRIPTION"
# R writes the author and the maintainer that its own check asks for, out of `Authors@R`.
(cd "$work_dir" && R CMD build "$package_dir") >&2
built_dir="$work_dir/built"
mkdir "$built_dir"
tar -xzf "$work_dir/$(basename "$archive")" -C "$built_dir"
# R signs a package with the login name of whoever builds it.
sed 's/^\(Packaged: [^;]*;\) .*/\1 qrace.control/' "$built_dir/qrace.control/DESCRIPTION" > "$work_dir/DESCRIPTION"
mv "$work_dir/DESCRIPTION" "$built_dir/qrace.control"
"$r_dir/../scripts/pack-folder.sh" "$built_dir/qrace.control" "$archive"
echo "$archive"
