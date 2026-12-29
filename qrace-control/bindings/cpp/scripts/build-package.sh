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
# Builds the package for the system this runs on: an archive in packages/ of a folder with the headers, the
# two libraries and what pkg-config and CMake read of them. Says where the archive is.

set -eu

cpp_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$cpp_dir/../.." && pwd)
case "$(uname -s) $(uname -m)" in
"Darwin arm64") system=macos-arm64 extension=dylib ;;
"Linux aarch64") system=linux-arm64 extension=so ;;
"Linux x86_64") system=linux-x86_64 extension=so ;;
*)
    echo "The package is not built for $(uname -s) on $(uname -m)" >&2
    exit 1
    ;;
esac
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$repository_dir/Cargo.toml" | head -1)
package_name="qrace-control-$version-$system"
archive="$cpp_dir/packages/$package_name.tar.gz"
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
package_dir="$work_dir/$package_name"

cmake_dir="$package_dir/lib/cmake/qrace-control"
mkdir -p "$cpp_dir/packages" "$package_dir/lib/pkgconfig" "$cmake_dir"
cp -R "$cpp_dir/include" "$package_dir/include"
cp -R "$cpp_dir/generated" "$package_dir/include/qrace_control/generated"
cp "$repository_dir/crates/interface/c/include/qrace_control.h" "$package_dir/include"
cp "$repository_dir/crates/twin/c/include/qrace_twin.h" "$package_dir/include"
cp "$repository_dir/LICENSE" "$repository_dir/NOTICE" "$package_dir"
for library in qrace-control qrace-twin; do
    library_name="lib$(printf '%s' "$library" | tr - _)_ffi.$extension"
    "$cpp_dir/../scripts/build-library.sh" "$library-ffi" "$package_dir/lib/$library_name" >&2
    sed "s/@version@/$version/" "$cpp_dir/pkgconfig/$library.pc.in" > "$package_dir/lib/pkgconfig/$library.pc"
done
cp "$cpp_dir/cmake/qrace-control-config.cmake" "$cmake_dir"
sed "s/@version@/$version/" "$cpp_dir/cmake/qrace-control-config-version.cmake.in" \
    > "$cmake_dir/qrace-control-config-version.cmake"
"$cpp_dir/../scripts/pack-folder.sh" "$package_dir" "$archive"
echo "$archive"
